//! What stands on the map and can be acted on: NPCs and the objects that have options. Built once at startup from
//! the content and the exported maps; the world never reads files.

use shared::collision::CollisionMap;
use shared::containers::Layout;
use shared::content::AbilityDef;
use shared::content::{Content, Data, FightDef, GearDef, MakeDef, NpcDef, VarValue, gather_of};
use shared::coords::TileCoord;
use shared::map::{Condition, WorldMap};
use shared::reach::Footprint;
use shared::shop::CURRENCY_KEY;
use shared::stages::Stages;
use shared::stats::{StatId, StatTable};
use std::collections::btree_map::Entry;
use std::collections::{BTreeMap, BTreeSet};
use std::sync::Arc;

/// The content variable that holds a player's combat style.
const COMBAT_STYLE_KEY: &str = "var.combat_style";
const AUTO_RETALIATE_KEY: &str = "var.auto_retaliate";
/// The content variable that counts a character's minutes in the world.
const PLAYTIME_KEY: &str = "var.playtime";

/// The vars the engine counts a character's life in, where the content declares them.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Record {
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

/// That a thing can be worked at, as far as the engine cares; what comes of it is its script's.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct WorkSpot {
    /// The menu entries that set to work.
    pub options: Vec<String>,
    /// What a worker is told when it moves to another of its places.
    pub moved: Option<String>,
}

/// Something made at a station, as far as the Make window cares; items and the station are content ids.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Recipe {
    /// For `def`.
    pub key: String,
    /// The station's menu entry that opens the window.
    pub option: String,
    pub station: u32,
    /// `(item, how many)`.
    pub inputs: Vec<(u32, u32)>,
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
    /// What it leaves is rolled for everyone credited with it, not once.
    pub each: bool,
    /// Health it gets back every beat of a fight.
    pub mends: u32,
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
    pub work: Option<WorkSpot>,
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
    /// The condition it is there under, by its place in `Scene::stages`; `None` for always.
    pub when: Option<usize>,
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
    pub work: Option<WorkSpot>,
    /// The condition it is there under, by its place in `Scene::stages`; `None` for always.
    pub when: Option<usize>,
    /// The same kind of thing on the same tile at other stages.
    pub also: Vec<SceneObject>,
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

/// The conditions of the maps, ready for the world to ask about.
#[derive(Clone, Default)]
pub struct StageSet {
    pub stages: Stages,
    /// Each condition's var, by content id, and the value of someone who has never touched it.
    pub vars: Vec<(u32, i32)>,
    /// What is in the way of an NPC that is only there under a condition.
    pub beside: Vec<Arc<CollisionMap>>,
}

impl StageSet {
    fn new(content: &Content, stages: &Stages) -> StageSet {
        let var = |key: &str| {
            let default = content.defs.vars.get(key).map_or(0, |v| match v.default {
                VarValue::Int(n) => n,
                VarValue::Bool(b) => i32::from(b),
            });
            (content.ids.id(key).unwrap_or(0), default)
        };
        StageSet {
            vars: stages.whens().iter().map(|w| var(&w.var)).collect(),
            beside: stages.beside_maps(),
            stages: stages.clone(),
        }
    }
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

#[derive(Clone, Default)]
pub struct Scene {
    /// What is there, and in the way, at each stage of a player's progress.
    pub stages: StageSet,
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
    /// What each item is called, by content id.
    pub titles: BTreeMap<u32, String>,
    pub spawns: Vec<ItemSpawn>,
    /// Each shop's own lines as `(item, count)`, by content id.
    pub shops: BTreeMap<u32, Vec<(u32, u32)>>,
    /// The shops that are buy-back counters, and how many times the usual price each asks.
    pub buy_backs: BTreeMap<u32, u32>,
    /// `(restock, clear)` beats of the shops that say; the others take the usual ones.
    pub shop_times: BTreeMap<u32, (u32, u32)>,
    /// The item that shops take and pay.
    pub currency: u32,
    /// By content id.
    pub vars: BTreeMap<u32, VarInfo>,
    /// The variable holding which combat style a player chose, if the content has it.
    pub combat_style: Option<u32>,
    /// The variable holding whether a player strikes back when struck, if the content has it.
    pub auto_retaliate: Option<u32>,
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
                let npc = scene_npc(content, stats, &spawn.key, def, pos, movement)?;
                let when = map.stages.index_of(&spawn.condition());
                Some(SceneNpc { when, ..npc })
            })
            .collect();
        let mut objects: BTreeMap<ObjectKey, SceneObject> = BTreeMap::new();
        let usable = map.objects.iter().filter_map(|placed| {
            let def = content.defs.objects.get(&placed.key)?;
            if def.options.is_empty() {
                return None;
            }
            let id = content.ids.id(&placed.key)?;
            let object = SceneObject {
                footprint: Footprint::of_object(def, placed.x, placed.y, placed.rot, placed.plane),
                rot: placed.rot,
                standable: !def.blocks_walk,
                options: def.options.clone(),
                work: work_spot(content, stats, &def.data),
                when: map.stages.index_of(&Condition::of_object(placed, def)),
                also: Vec::new(),
            };
            Some(((id, placed.x, placed.y, placed.plane), object))
        });
        for (key, object) in usable {
            match objects.entry(key) {
                Entry::Vacant(free) => {
                    free.insert(object);
                }
                Entry::Occupied(mut first) => first.get_mut().also.push(object),
            }
        }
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
        let titles = content.defs.items.iter();
        let titles = titles
            .filter_map(|(key, def)| Some((content.ids.id(key)?, def.name.clone())))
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
            .makes()
            .filter_map(|(key, def)| {
                Some((content.ids.id(key)?, recipe(content, stats, key, &def)?))
            })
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
            stages: StageSet::new(content, &map.stages),
            rails,
            arrival_shots: arrival_shots(),
            stops,
            stop_names,
            unlocks,
            vars,
            combat_style: content.ids.id(COMBAT_STYLE_KEY),
            auto_retaliate: content.ids.id(AUTO_RETALIATE_KEY),
            playtime: content.ids.id(PLAYTIME_KEY),
            record: Record {
                felled: content.ids.id("var.record_felled"),
                knocked_out: content.ids.id("var.record_knocked_out"),
            },
            shops,
            shop_times: content
                .defs
                .shops
                .iter()
                .filter_map(|(key, def)| {
                    let times = (def.restock_beats, def.clear_beats);
                    Some((content.ids.id(key)?, times))
                })
                .collect(),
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
            titles,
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
            work: work_spot(content, stats, &def.data),
            fight: def
                .fight
                .as_ref()
                .map(|f| fight(content, f, def.combat_level.unwrap_or(0))),
        },
        when: None,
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

fn recipe(content: &Content, stats: &StatTable, key: &str, def: &MakeDef) -> Option<Recipe> {
    let id = |key: &String| content.ids.id(key);
    let inputs = def.inputs.iter();
    Some(Recipe {
        key: key.to_string(),
        option: stats.make_option(stats.id(&def.stat)?)?.to_string(),
        station: id(&def.station)?,
        inputs: inputs
            .map(|(key, &n)| Some((id(key)?, n)))
            .collect::<Option<_>>()?,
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
        each: def.each,
        mends: def.mends,
        always: lines(&def.drops.always),
        main: lines(&def.drops.main),
        nothing: def.drops.nothing,
    }
}

fn work_spot(content: &Content, stats: &StatTable, data: &Data) -> Option<WorkSpot> {
    let gather = gather_of(data)?.ok()?;
    Some(WorkSpot {
        options: gather.options(stats.gather_option(stats.id(&gather.stat)?)?),
        moved: content
            .defs
            .stat_text(&gather.stat, "moved")
            .map(str::to_string),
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
        let placed = |key: &str| map.npcs.iter().any(|n| n.key == key);
        for key in ["npc.acres_nurse", "npc.city_medic", "npc.clinic_medic"] {
            assert!(
                content.defs.npcs[key].clinic && placed(key),
                "{key}: no clinic"
            );
        }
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
        for (key, recipe) in content.defs.makes() {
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

        // Everything placed here made it into the world, and the folk the town is built round are among it. Anyone
        // else may be added.
        assert_eq!(scene.npcs.len(), map.npcs.len(), "a placed NPC was dropped");
        for key in [
            "npc.bank_clerk_odile",
            "npc.clinic_medic",
            "npc.dockhand_mara",
            "npc.feral_dog",
            "npc.yard_guard",
        ] {
            let id = content.ids.id(key).unwrap();
            assert!(scene.npcs.iter().any(|n| n.npc == id), "{key} is gone");
        }
        for key in ["npc.deep_water", "npc.eel_run", "npc.fishing_spot"] {
            let id = content.ids.id(key).unwrap();
            let spots: Vec<_> = scene.npcs.iter().filter(|n| n.npc == id).collect();
            assert!(spots.len() >= 2, "{key}: {} left", spots.len());
            for spot in spots {
                let places = match &spot.life.movement {
                    Movement::Places(places) => places.len(),
                    _ => 0,
                };
                assert!(places >= 2, "{key} at {:?} has nowhere to go", spot.pos);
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
        assert!(scene.objects.keys().filter(|k| k.0 == heap).count() >= 3);
        let with_options =
            |o: &&shared::map::Placement| !content.defs.objects[&o.key].options.is_empty();
        assert_eq!(
            scene.objects.len(),
            map.objects.iter().filter(with_options).count(),
            "exactly the placed things with options"
        );

        // Every recipe's station stands somewhere in the world (not only here) and offers it.
        let whole = shared::map::load_maps(&root, &content.defs).ok().unwrap();
        let world = Scene::new(&content, &whole);
        let mut rungs = BTreeSet::new();
        for (key, recipe) in content.defs.makes() {
            let stat = world.stats.id(&recipe.stat).unwrap();
            rungs.insert((stat, recipe.level));
            let option = world.stats.make_option(stat).unwrap();
            let station = content.ids.id(&recipe.station).unwrap();
            assert!(
                world
                    .objects
                    .iter()
                    .any(|(k, o)| k.0 == station && o.options.iter().any(|o| o == option)),
                "{key}: place {} on a map, with \"{option}\" in its options",
                recipe.station
            );
            // A recipe only burns if its skill has words for burning (`burnt` in `data/core/stats.toml`).
            let burns = content.defs.stat_text(&recipe.stat, "burnt").is_some();
            assert!(
                recipe.burns.is_none() || burns,
                "{key}: {} has no `burnt` line",
                recipe.stat
            );
        }
        assert_eq!(scene.recipes.len(), content.defs.recipes.len());
        // The ladders (docs/design/progression-ladders.md) have no gaps: something opens at each of these levels.
        let fabrication = [1, 3, 5, 10, 15, 20, 25, 30, 40, 50, 55, 60, 70, 80, 90, 99]
            .map(|level| (StatId::FABRICATION, level));
        let cooking = [
            1, 5, 10, 15, 20, 25, 30, 40, 45, 50, 60, 65, 70, 80, 85, 90, 99,
        ]
        .map(|level| (StatId::COOKING, level));
        let made = fabrication.into_iter().chain(cooking);
        for rung in made {
            assert!(rungs.contains(&rung), "no recipe at {rung:?}");
        }
        let item = |key: &str| content.ids.id(key).unwrap();
        for (key, recipe) in content.defs.makes() {
            let mut inputs = scene.recipes[&content.ids.id(key).unwrap()].inputs.clone();
            inputs.sort_unstable();
            let mut wanted: Vec<_> = recipe.inputs.iter().map(|(k, &n)| (item(k), n)).collect();
            wanted.sort_unstable();
            assert_eq!(inputs, wanted, "{key}");
        }
        let opens = |skill, level| {
            let found = scene.unlocks.iter();
            let found = found.filter(|u| u.stat == skill && u.level == level);
            found.map(|u| u.name.as_str()).collect::<Vec<_>>()
        };
        // What the level-up card says a level opens.
        assert!(opens(StatId::FABRICATION, 5).contains(&"eel trap"));
        assert!(opens(StatId::COOKING, 15).contains(&"mudcarp"));

        // Every source of every gathering skill is out there with its tool to be had.
        let out_there = |key: &str| {
            let id = content.ids.id(key).unwrap();
            let standing = scene.objects.iter();
            standing
                .filter(|(k, o)| k.0 == id && o.work.is_some())
                .count()
                > 0
                || scene
                    .npcs
                    .iter()
                    .any(|n| n.npc == id && n.life.work.is_some())
        };
        let found: BTreeSet<(StatId, u8)> = content
            .defs
            .gathers()
            .filter(|(key, ..)| out_there(key))
            .map(|(_, g, _)| (scene.stats.id(&g.stat).unwrap(), g.level))
            .collect();
        let ladder = [StatId::SALVAGING, StatId::FISHING]
            .into_iter()
            .flat_map(|skill| [1, 5, 15].map(|level| (skill, level)));
        let digging = scene.stats.id("stat.excavation").unwrap();
        let digs = [1, 5, 15].map(|level| (digging, level));
        for rung in digs {
            assert!(rungs.contains(&rung), "nothing to restore at {rung:?}");
        }
        for rung in ladder.chain([(digging, 1)]) {
            assert!(found.contains(&rung), "nothing to gather at {rung:?}");
        }
        for key in ["item.pry_bar", "item.hand_line", "item.site_brush"] {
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
        assert!(bankable("object.teller_window") >= 1);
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
        assert_eq!(
            scene.shops[&stall].len(),
            content.defs.shops["shop.junction_stall"].stock.len(),
            "Bel's whole shelf"
        );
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
        assert!(
            scene.items[&id("item.empty_tin")].value > 0,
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
