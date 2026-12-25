//! The object catalogue and map squares for GDScript, read through the same `shared` loaders as the server. Used by
//! the game to build the world and by the map tools in the editor.

use crate::numeric::{tile_f32, usize_i64};
use godot::prelude::*;
use shared::collision::CollisionMap;
use shared::combat::{
    AbilityKind, Levels, START_CONSTITUTION, combat_level, max_hit, style_strength,
};
use shared::constants::{INTEREST_HYSTERESIS, INTEREST_RADIUS, TICK_MS, TICKS_PER_BEAT};
use shared::containers::Layout;
use shared::content::Facing;
use shared::content::{
    ContentError, DataValue, Defs, IdLock, LOCK_FILE, ObjectShape, VarValue, load_defs,
};
use shared::coords::TileCoord;
use shared::implant::capacity;
use shared::map::HEIGHT_STEP_METRES;
use shared::map::{Condition, MapSquare, load_maps, read_squares};
use shared::pathfinding::find_path;
use shared::shop::{CURRENCY_KEY, buy_price, sell_price};
use shared::stages::Stages;
use shared::steer::slide;
use std::collections::BTreeMap;
use std::path::Path;
use std::time::Duration;

/// How the client shows a stat: its name, and what the free `data` of its declaration says. Empty where it says nothing.
#[derive(Debug, PartialEq, Eq)]
struct SkillLook<'a> {
    name: &'a str,
    about: &'a str,
    /// Names one of the client's drawn pictures.
    icon: &'a str,
    /// The menu options of what gathers or makes with this stat.
    gather: &'a str,
    make: &'a str,
}

fn skill_looks(defs: &Defs) -> Vec<SkillLook<'_>> {
    defs.stats
        .iter()
        .map(|(key, def)| {
            let data = |field: &str| defs.stat_text(key, field).unwrap_or_default();
            SkillLook {
                name: def.name.as_str(),
                about: data("about"),
                icon: data("icon"),
                gather: data("gather"),
                make: data("make"),
            }
        })
        .collect()
}

/// The text at `path` (field names joined by dots) in the free `data` of an object or NPC; "" where there is none.
fn text_at<'a>(defs: &'a Defs, key: &str, path: &str) -> &'a str {
    let objects = defs.objects.get(key).map(|o| &o.data);
    let Some(data) = objects.or_else(|| defs.npcs.get(key).map(|n| &n.data)) else {
        return "";
    };
    let mut fields = path.split('.');
    let mut found = fields.next().and_then(|field| data.get(field));
    for field in fields {
        found = match found {
            Some(DataValue::Table(table)) => table.get(field),
            _ => None,
        };
    }
    match found {
        Some(DataValue::Text(text)) => text,
        _ => "",
    }
}

#[derive(GodotClass)]
#[class(tool, init, base = RefCounted)]
pub struct ContentLibrary {
    base: Base<RefCounted>,
    defs: Defs,
    /// Empty if the lock file cannot be read; every id then reads as 0.
    ids: IdLock,
    /// By `(sx, sy, level)`.
    squares: BTreeMap<(i32, i32, i16), MapSquare>,
    /// What blocks walking, as the server has it. `None` until `load_collision`.
    collision: Option<CollisionMap>,
    /// What that is made of at each stage, and the synced vars that say which one the player is at, by id.
    stages: Stages,
    vars: BTreeMap<u32, i32>,
    last_error: String,
}

/// The fingerprint a server using this content folder would send.
pub fn map_fingerprint(root: &Path) -> Result<u64, String> {
    let defs = load_defs(root).map_err(|e| describe(&e))?;
    load_maps(root, &defs)
        .map(|map| map.fingerprint)
        .map_err(|e| describe(&e))
}

fn strings(list: &[String]) -> PackedStringArray {
    list.iter().map(|s| GString::from(s.as_str())).collect()
}

fn describe(errors: &[ContentError]) -> String {
    let first = errors.first().map(ToString::to_string).unwrap_or_default();
    match errors.len() {
        0 | 1 => first,
        n => format!("{first} (and {} more; run content-check)", n - 1),
    }
}

/// `{var (key), from, until}`, each only where the condition says.
fn add_condition(entry: &mut VarDictionary, condition: &Condition<'_>) {
    if let Some(var) = condition.var {
        entry.set("var", var);
        for (name, bound) in [("from", condition.from), ("until", condition.until)] {
            if let Some(bound) = bound {
                entry.set(name, i64::from(bound));
            }
        }
    }
}

#[godot_api]
impl ContentLibrary {
    /// Read the definitions under `path`. Returns `false` and sets `last_error()` if they are broken.
    #[func]
    fn load(&mut self, path: GString) -> bool {
        self.last_error.clear();
        self.squares.clear();
        self.collision = None;
        let root = path.to_string();
        let root = Path::new(&root);
        self.ids = std::fs::read_to_string(root.join(LOCK_FILE))
            .ok()
            .and_then(|text| IdLock::parse(&text).ok())
            .unwrap_or_default();
        match load_defs(root) {
            Ok(defs) => {
                self.defs = defs;
                true
            }
            Err(e) => {
                self.defs = Defs::default();
                self.last_error = describe(&e);
                false
            }
        }
    }

    /// Read the map squares under `path`. Separate from `load`: the editor needs the catalogue before any export.
    #[func]
    fn load_squares(&mut self, path: GString) -> bool {
        match read_squares(Path::new(&path.to_string())) {
            Ok(squares) => {
                self.squares = squares
                    .into_iter()
                    .map(|s| ((s.square.0, s.square.1, s.level), s))
                    .collect();
                true
            }
            Err(e) => {
                self.squares.clear();
                self.last_error = describe(&e);
                false
            }
        }
    }

    /// Build what `can_walk` asks about, from the content under `path` (after `load`). Apart from `load_squares`
    /// because it checks the maps as the server does, which the editor's tools must not require.
    #[func]
    fn load_collision(&mut self, path: GString) -> bool {
        match load_maps(Path::new(&path.to_string()), &self.defs) {
            Ok(map) => {
                self.stages = map.stages;
                self.collision = Some(self.collision_now());
                true
            }
            Err(e) => {
                self.collision = None;
                self.last_error = describe(&e);
                false
            }
        }
    }

    /// The server's synced vars (id -> value), for what is there and in the way at the player's stage. Whether anything
    /// that is there may have changed.
    #[func]
    fn set_vars(&mut self, values: VarDictionary) -> bool {
        let before = self.holding();
        for (id, value) in values.iter_shared().typed::<i64, i64>() {
            if let (Ok(id), Ok(value)) = (u32::try_from(id), i32::try_from(value)) {
                self.vars.insert(id, value);
            }
        }
        let changed = self.holding() != before;
        if changed && self.collision.is_some() {
            self.collision = Some(self.collision_now());
        }
        changed
    }

    /// Whether an object of `square` is there at the player's stage ("appears when").
    #[func]
    fn is_there(&self, placed: VarDictionary) -> bool {
        let Some(var) = placed.get("var") else {
            return true;
        };
        let value = i64::from(self.var_value(&var.to::<GString>().to_string()));
        let bound = |name: &str| placed.get(name).map(|n| n.to::<i64>());
        bound("from").is_none_or(|from| value >= from)
            && bound("until").is_none_or(|until| value < until)
    }

    fn var_value(&self, key: &str) -> i32 {
        let told = self.ids.id(key).and_then(|id| self.vars.get(&id));
        told.copied().unwrap_or_else(|| {
            let default = self.defs.vars.get(key).map(|v| &v.default);
            default.map_or(0, |value| match value {
                VarValue::Int(n) => *n,
                VarValue::Bool(b) => i32::from(*b),
            })
        })
    }

    fn holding(&self) -> Vec<bool> {
        self.stages.holding(|key| self.var_value(key))
    }

    fn collision_now(&self) -> CollisionMap {
        self.stages.collision(&self.holding())
    }

    /// Whether a walk from one tile gets all the way to another, by the server's own path finding. With no
    /// collision loaded the answer is yes.
    #[func]
    fn can_walk(&self, from: Vector2i, to: Vector2i, level: i64) -> bool {
        let Ok(level) = i16::try_from(level) else {
            return false;
        };
        self.collision.as_ref().is_none_or(|collision| {
            let from = TileCoord::new(from.x, from.y, level);
            find_path(collision, from, TileCoord::new(to.x, to.y, level)).reached
        })
    }

    /// Where someone at `from` who moves by `by` ends up, sliding along what is in the way, as the server will judge it.
    /// Places are as `GameConnection.entity_position` gives them. With no collision loaded nothing is in the way.
    #[func]
    fn slide(&self, from: Vector2, by: Vector2, level: i64) -> Vector2 {
        let (Some(collision), Ok(level)) = (&self.collision, i16::try_from(level)) else {
            return from + by;
        };
        let half = 0.5;
        let to = slide(
            collision,
            level,
            (from.x + half, from.y + half),
            (by.x, by.y),
        );
        Vector2::new(to.0 - half, to.1 - half)
    }

    /// The collision flags of a tile as the bits of `shared::collision::CollisionFlags`, for the debug overlay.
    /// 0 with no collision loaded.
    #[func]
    fn collision_flags(&self, tile: Vector2i, level: i64) -> i64 {
        let Ok(level) = i16::try_from(level) else {
            return 0;
        };
        self.collision.as_ref().map_or(0, |collision| {
            i64::from(collision.get(TileCoord::new(tile.x, tile.y, level)).0)
        })
    }

    /// The tiles a walk would go through, by the server's own path finding, without the one it starts on.
    #[func]
    fn path(&self, from: Vector2i, to: Vector2i, level: i64) -> PackedVector2Array {
        let (Some(collision), Ok(level)) = (&self.collision, i16::try_from(level)) else {
            return PackedVector2Array::new();
        };
        let from = TileCoord::new(from.x, from.y, level);
        find_path(collision, from, TileCoord::new(to.x, to.y, level))
            .steps
            .iter()
            .map(|t| Vector2::new(tile_f32(t.x), tile_f32(t.y)))
            .collect()
    }

    /// How many tiles away something comes into view, and how far before it is dropped again.
    #[func]
    fn interest_radius() -> Vector2i {
        let enter = INTEREST_RADIUS;
        Vector2i::new(enter, enter + INTEREST_HYSTERESIS)
    }

    /// The containers the content declares, or the shipped ones.
    fn layout(&self) -> Layout {
        Layout::new(&self.defs).unwrap_or_default()
    }

    /// A stat's name as the player reads it; empty for a key that is not one.
    fn stat_name(&self, key: &str) -> &str {
        self.defs.stats.get(key).map_or("", |s| s.name.as_str())
    }

    /// The text at a dotted `path` in the free `data` of an object or NPC, for scripts that know what it means; "" for
    /// an unknown key or path, or a value that is not text.
    #[func]
    fn data_text(&self, key: GString, path: GString) -> GString {
        text_at(&self.defs, &key.to_string(), &path.to_string()).into()
    }

    /// Every stat as `{name, about, icon, gather, make}`, each "" where its declaration says nothing.
    #[func]
    fn skills(&self) -> VarArray {
        skill_looks(&self.defs)
            .into_iter()
            .map(|skill| {
                vdict! {
                    "name" => skill.name,
                    "about" => skill.about,
                    "icon" => skill.icon,
                    "gather" => skill.gather,
                    "make" => skill.make,
                }
                .to_variant()
            })
            .collect()
    }

    /// What levels open, as `{skill, level, name}`, lowest levels first.
    #[func]
    fn unlocks(&self) -> VarArray {
        self.defs
            .unlocks()
            .into_iter()
            .map(|(skill, level, name)| {
                vdict! { "skill" => self.stat_name(&skill), "level" => i64::from(level), "name" => name.as_str() }
                    .to_variant()
            })
            .collect()
    }

    #[func]
    fn last_error(&self) -> GString {
        GString::from(self.last_error.as_str())
    }

    #[func]
    fn object_keys(&self) -> PackedStringArray {
        self.defs
            .objects
            .keys()
            .map(|key| GString::from(key.as_str()))
            .collect()
    }

    /// Every ability as `{id, key, name, description, kind, skill, level, cooldown (seconds), cost, targeted}`: the
    /// melee ones before the ranged, then the basic ones first, each kind by level.
    #[func]
    fn abilities(&self) -> VarArray {
        let mut list: Vec<_> = self.defs.abilities.iter().collect();
        // Implant abilities come last: they are not there for everybody.
        list.sort_by_key(|(_, a)| {
            let implant = a.kind == AbilityKind::Implant;
            let ranged = a.stat.as_deref() == Some("stat.ranged");
            (implant, ranged, a.kind.cost(), a.level, a.name.clone())
        });
        list.into_iter()
            .map(|(key, def)| {
                let kind = match def.kind {
                    AbilityKind::Basic => "Basic",
                    AbilityKind::Threshold => "Threshold",
                    AbilityKind::Ultimate => "Ultimate",
                    AbilityKind::Implant => "Implant",
                };
                let beats = u64::from(def.cooldown) * TICKS_PER_BEAT;
                vdict! {
                    "id" => i64::from(self.ids.id(key).unwrap_or(0)),
                    "key" => key.as_str(),
                    "name" => def.name.as_str(),
                    "description" => def.description.as_str(),
                    "kind" => kind,
                    "skill" => def.stat.as_deref().map_or("", |s| self.stat_name(s)),
                    "charge" => i64::from(def.charge),
                    "level" => i64::from(def.level),
                    "cooldown" => Duration::from_millis(beats * TICK_MS).as_secs_f64(),
                    "cost" => i64::from(def.kind.cost()),
                    "targeted" => !def.hits.is_empty(),
                }
                .to_variant()
            })
            .collect()
    }

    /// `{key, id, name, examine, options, model, category, width, length, wall, blocks_walk,
    /// blocks_projectiles, flipped}`, or an empty
    /// dictionary for an unknown key. `flipped`: drawn as its model's mirror image. Scenery has an empty name.
    #[func]
    fn object(&self, key: GString) -> VarDictionary {
        let key = key.to_string();
        let Some(def) = self.defs.objects.get(&key) else {
            return VarDictionary::new();
        };
        vdict! {
            "key" => key.as_str(),
            "id" => i64::from(self.ids.id(&key).unwrap_or(0)),
            "name" => def.name.as_deref().unwrap_or_default(),
            "examine" => def.examine.as_deref().unwrap_or_default(),
            "options" => &strings(&def.options),
            "model" => def.model.as_str(),
            "category" => def.category.as_str(),
            "width" => i64::from(def.width),
            "length" => i64::from(def.length),
            "wall" => def.shape == ObjectShape::Wall,
            "blocks_walk" => def.blocks_walk,
            "blocks_projectiles" => def.blocks_projectiles,
            "flipped" => self.defs.is_flipped(&key),
        }
    }

    /// `{name, examine, options, level (0 for none), model, size, facing (quarter turns from south, anticlockwise)}` of the NPC with content id `id`, or empty.
    #[func]
    fn npc(&self, id: i64) -> VarDictionary {
        let found = self
            .defs
            .npcs
            .iter()
            .find(|(key, _)| self.ids.id(key).map(i64::from) == Some(id));
        let Some((key, def)) = found else {
            return VarDictionary::new();
        };
        vdict! {
            "key" => key.as_str(),
            "name" => def.name.as_str(),
            "examine" => def.examine.as_str(),
            "options" => &strings(&def.options),
            "level" => i64::from(def.combat_level.unwrap_or(0)),
            "model" => def.model.as_str(),
            "size" => i64::from(def.size),
            "role" => def.role.as_str(),
            "facing" => match def.facing {
                Facing::South => 0_i64,
                Facing::East => 1,
                Facing::North => 2,
                Facing::West => 3,
            },
        }
    }

    /// The id of a content key such as `var.combat_style`, 0 for one that is not there.
    #[func]
    fn id_of(&self, key: GString) -> i64 {
        i64::from(self.ids.id(&key.to_string()).unwrap_or(0))
    }

    /// Every quest as `{name, giver, log, done: [{at, rewards}], var (content id), steps: [{at, having (item id, 0 for none), text, places: [Vector3i
    /// (x, y, level)]}]}`.
    /// What the character and combat windows say about fighting with these levels (by skill name; one that is not there is
    /// where everybody starts), worn items and style:
    /// `{level, max_hit, gun, accuracy, armour}`.
    #[func]
    fn combat_figures(
        &self,
        levels: VarDictionary,
        worn: PackedInt64Array,
        style: i64,
    ) -> VarDictionary {
        let level = |skill: &str, start: u8| {
            let told = levels.get(skill).and_then(|n| n.try_to::<i64>().ok());
            told.and_then(|n| u8::try_from(n).ok()).unwrap_or(start)
        };
        let levels = Levels {
            attack: level("Attack", 1),
            strength: level("Strength", 1),
            defence: level("Defence", 1),
            constitution: level("Constitution", START_CONSTITUTION),
            ranged: level("Ranged", 1),
        };
        let (mut accuracy, mut damage, mut armour, mut gun) = (0, 0, 0, false);
        for &id in worn.as_slice() {
            let gear = self
                .defs
                .items
                .iter()
                .find(|(key, _)| self.ids.id(key).map(i64::from) == Some(id))
                .and_then(|(_, def)| def.gear);
            if let Some(gear) = gear {
                accuracy += gear.accuracy;
                damage += gear.damage;
                armour += gear.armour;
                gun |= gear.range > 0;
            }
        }
        let strength = if gun { levels.ranged } else { levels.strength }
            .saturating_add(style_strength(u8::try_from(style).unwrap_or(0), gun));
        vdict! {
            "level" => i64::from(combat_level(levels)),
            "max_hit" => i64::from(max_hit(strength, damage)),
            "gun" => gun,
            "accuracy" => i64::from(accuracy),
            "armour" => i64::from(armour),
        }
    }

    #[func]
    fn quests(&self) -> VarArray {
        let id = |key: &str| i64::from(self.ids.id(key).unwrap_or(0));
        self.defs
            .quests
            .values()
            .map(|quest| {
                let steps: VarArray = quest
                    .steps
                    .iter()
                    .map(|step| {
                        let at: PackedInt32Array = step.at.iter().copied().collect();
                        let places: VarArray = step
                            .places
                            .iter()
                            .map(|p| Vector3i::new(p[0], p[1], p[2]).to_variant())
                            .collect();
                        vdict! {
                            "at" => &at,
                            "having" => step.having.as_deref().map_or(0, id),
                            "text" => step.text.as_str(),
                            "places" => &places,
                            "npc" => step.npc.as_deref().map_or(0, id),
                        }
                        .to_variant()
                    })
                    .collect();
                let log: VarArray = quest
                    .log
                    .iter()
                    .map(|line| {
                        let at: PackedInt32Array = line.at.iter().copied().collect();
                        vdict! { "at" => &at, "text" => line.text.as_str() }.to_variant()
                    })
                    .collect();
                let done: VarArray = quest
                    .done
                    .iter()
                    .map(|end| {
                        let at: PackedInt32Array = end.at.iter().copied().collect();
                        let rewards: PackedStringArray = end
                            .rewards
                            .iter()
                            .map(|r| GString::from(r.as_str()))
                            .collect();
                        vdict! { "at" => &at, "rewards" => &rewards }.to_variant()
                    })
                    .collect();
                let requires: PackedStringArray = quest
                    .requires
                    .iter()
                    .map(|r| GString::from(r.as_str()))
                    .collect();
                vdict! {
                    "name" => quest.name.as_str(),
                    "region" => quest.region.as_str(),
                    "difficulty" => quest.difficulty.as_str(),
                    "length" => quest.length.as_str(),
                    "requires" => &requires,
                    "giver" => quest.giver.as_str(),
                    "npc" => quest.npc.as_deref().map_or(0, id),
                    "log" => &log,
                    "done" => &done,
                    "var" => id(&quest.var),
                    "start" => quest.start.as_str(),
                    "steps" => &steps,
                }
                .to_variant()
            })
            .collect()
    }

    /// The gear slots' names, in slot order.
    #[func]
    fn gear_slots(&self) -> PackedStringArray {
        let slots = &self.layout().equipment;
        (0..slots.slot_count())
            .map(|slot| GString::from(Layout::label(slots, slot).as_str()))
            .collect()
    }

    /// The implant slots' names, in the order implants are stored by.
    #[func]
    fn implant_slots(&self) -> PackedStringArray {
        let slots = &self.layout().implants;
        (0..slots.slot_count())
            .map(|slot| GString::from(Layout::label(slots, slot).as_str()))
            .collect()
    }

    /// The load of implants a Constitution level can carry.
    #[func]
    fn implant_capacity(&self, constitution: i64) -> i64 {
        i64::from(capacity(u8::try_from(constitution).unwrap_or(0)))
    }

    /// `{key, name, examine, model, stackable, actions, worn_model, wear_slot, accuracy, damage, armour, speed,
    /// buy_price, sell_price}` of the item with content
    /// id `id`, or empty. `wear_slot` is its place in `gear_slots`, or -1. The prices are a shop's: what it asks, and
    /// what it pays (0 if it will not buy).
    #[func]
    fn item(&self, id: i64) -> VarDictionary {
        let found = self
            .defs
            .items
            .iter()
            .find(|(key, _)| self.ids.id(key).map(i64::from) == Some(id));
        let Some((key, def)) = found else {
            return VarDictionary::new();
        };
        vdict! {
            "key" => key.as_str(),
            "name" => def.name.as_str(),
            "examine" => def.examine.as_str(),
            "model" => def.model.as_str(),
            "stackable" => def.stackable,
            "gun" => def.gear.is_some_and(|g| g.range > 0),
            "accuracy" => def.gear.map_or(0, |g| i64::from(g.accuracy)),
            "damage" => def.gear.map_or(0, |g| i64::from(g.damage)),
            "armour" => def.gear.map_or(0, |g| i64::from(g.armour)),
            "speed" => def.gear.map_or(0, |g| i64::from(g.speed)),
            "heal" => i64::from(def.heal),
            "charge" => i64::from(def.charge),
            "implant_slot" => def
                .implant
                .as_ref()
                .and_then(|i| self.layout().implant_slot(&i.slot))
                .map_or(-1, usize_i64),
            "load" => def.implant.as_ref().map_or(0, |i| i64::from(i.load)),
            "gives" => def.implant.as_ref().and_then(|i| i.ability.as_deref())
                .and_then(|a| self.ids.id(a)).map_or(0, i64::from),
            "actions" => &strings(&def.actions),
            "worn_model" => def.wear.as_ref().map_or("", |w| w.model.as_str()),
            "wear_slot" => def
                .wear
                .as_ref()
                .and_then(|w| self.layout().gear_slot(&w.slot))
                .map_or(-1, usize_i64),
            "value" => i64::from(def.value),
            "tradeable" => def.tradeable,
            "buy_price" => i64::from(buy_price(def.value)),
            "sell_price" => if def.tradeable && key != CURRENCY_KEY {
                i64::from(sell_price(def.value))
            } else {
                0
            },
        }
    }

    /// `{name, keeper, buy_back}` of the shop with content id `id`, or empty. `keeper` is the name of the NPC who keeps
    /// it, or "". `buy_back` is above 0 for a buy-back counter: how many times the usual price it asks.
    #[func]
    fn shop(&self, id: i64) -> VarDictionary {
        let mut shops = self.defs.shops.iter();
        match shops.find(|(key, _)| self.ids.id(key).map(i64::from) == Some(id)) {
            Some((key, def)) => {
                let mut npcs = self.defs.npcs.values();
                let keeper = npcs.find(|n| n.shop.as_deref() == Some(key.as_str()));
                vdict! {
                    "name" => def.name.as_str(),
                    "keeper" => keeper.map_or("", |n| n.name.as_str()),
                    "buy_back" => i64::from(def.buy_back),
                }
            }
            None => VarDictionary::new(),
        }
    }

    /// What can be made at the object with content id `station`, easiest first: `{id, station_name, skill, level,
    /// output (item id), inputs: [{item, count, name}]}`.
    #[func]
    fn recipes(&self, station: i64) -> VarArray {
        let id = |key: &str| self.ids.id(key).map(i64::from);
        let mut found: Vec<_> = self
            .defs
            .makes()
            .filter(|(_, r)| id(&r.station) == Some(station))
            .collect();
        found.sort_by_key(|(key, r)| (r.level, *key));
        let mut list = VarArray::new();
        for (key, recipe) in found {
            let mut inputs = VarArray::new();
            for (item, &count) in &recipe.inputs {
                let name = self.defs.items.get(item).map(|i| i.name.to_lowercase());
                let input = vdict! {
                    "item" => id(item).unwrap_or(0),
                    "count" => i64::from(count),
                    "name" => name.unwrap_or_default().as_str(),
                };
                inputs.push(&input.to_variant());
            }
            let object = self.defs.objects.get(&recipe.station);
            let entry = vdict! {
                "id" => id(key).unwrap_or(0),
                "station_name" => object.and_then(|o| o.name.as_deref()).unwrap_or(""),
                "skill" => self.stat_name(&recipe.stat),
                "level" => i64::from(recipe.level),
                "output" => id(&recipe.output).unwrap_or(0),
                "inputs" => &inputs,
            };
            list.push(&entry.to_variant());
        }
        list
    }

    /// Every item's content id, in key order.
    #[func]
    fn item_ids(&self) -> PackedInt64Array {
        self.defs
            .items
            .keys()
            .filter_map(|key| self.ids.id(key).map(i64::from))
            .collect()
    }

    /// `{rows: PackedStringArray (north first), objects: [{key, x, y, rot, nudge (cm east, north), yaw (degrees), scale (percent)}], npcs: [{key, x, y, wander, leash}]}` of the
    /// square at `level` (0 is the ground), or empty if there is no such square. `leash` is 0 for one that does not fight.
    #[func]
    fn square(&self, square: Vector2i, level: i64) -> VarDictionary {
        let Ok(level) = i16::try_from(level) else {
            return VarDictionary::new();
        };
        let Some(map) = self.squares.get(&(square.x, square.y, level)) else {
            return VarDictionary::new();
        };
        let rows: PackedStringArray = map.rows.iter().map(|r| GString::from(r.as_str())).collect();
        let mut objects: Array<VarDictionary> = Array::new();
        for o in &map.objects {
            let mut entry = vdict! {
                "key" => o.key.as_str(),
                "x" => i64::from(o.x),
                "y" => i64::from(o.y),
                "rot" => i64::from(o.rot),
                "nudge" => Vector2i::new(i32::from(o.nudge.0), i32::from(o.nudge.1)),
                "yaw" => i64::from(o.yaw),
                "scale" => i64::from(o.scale),
            };
            if let Some(def) = self.defs.objects.get(&o.key) {
                add_condition(&mut entry, &Condition::of_object(o, def));
            }
            objects.push(&entry);
        }
        let mut npcs: Array<VarDictionary> = Array::new();
        for n in &map.npcs {
            let leash = self
                .defs
                .npcs
                .get(&n.key)
                .and_then(|d| d.fight.as_ref())
                .map_or(0, |f| i64::from(f.leash));
            let mut entry = vdict! {
                "key" => n.key.as_str(),
                "x" => i64::from(n.x),
                "y" => i64::from(n.y),
                "wander" => i64::from(n.wander),
                "leash" => leash,
            };
            add_condition(&mut entry, &n.condition());
            npcs.push(&entry);
        }
        vdict! { "rows" => &rows, "objects" => &objects, "npcs" => &npcs }
    }

    /// The ground squares that are not flat, as `{square, heights}`: the height in metres of the south-west corner of
    /// every tile, a row at a time from the south, so that index `y * 64 + x` is tile (x, y)'s.
    #[func]
    fn hills(&self) -> VarArray {
        self.squares
            .values()
            .filter(|map| !map.heights.is_empty())
            .map(|map| {
                let heights: PackedFloat32Array = map
                    .heights
                    .iter()
                    .rev()
                    .flatten()
                    .map(|&h| f32::from(h) * HEIGHT_STEP_METRES)
                    .collect();
                let square = Vector2i::new(map.square.0, map.square.1);
                vdict! { "square" => square, "heights" => &heights }.to_variant()
            })
            .collect()
    }

    /// Every level that has at least one square, lowest first.
    #[func]
    fn levels(&self) -> PackedInt64Array {
        let levels: std::collections::BTreeSet<i16> = self.squares.keys().map(|k| k.2).collect();
        levels.into_iter().map(i64::from).collect()
    }
}

#[cfg(test)]
mod tests {
    #![allow(
        clippy::unwrap_used,
        reason = "test code: a panic is the failure report"
    )]
    use super::*;
    use shared::content::StatDef;

    fn shipped() -> Defs {
        load_defs(&Path::new(env!("CARGO_MANIFEST_DIR")).join("../content")).unwrap()
    }

    #[test]
    fn the_text_at_a_path_in_data_is_found() {
        let defs = shipped();
        let found = text_at(&defs, "npc.fishing_spot", "gather.tool");
        assert_eq!(found, "item.hand_line");
        let found = text_at(&defs, "object.armoured_hulk", "gather.tool");
        assert_eq!(found, "item.cutting_torch");
    }

    #[test]
    fn there_is_no_text_at_an_unknown_key_or_path_or_in_a_value_of_another_kind() {
        let defs = shipped();
        assert_eq!(text_at(&defs, "npc.nobody", "gather.tool"), "");
        assert_eq!(text_at(&defs, "npc.fishing_spot", "gather.nothing"), "");
        assert_eq!(
            text_at(&defs, "npc.fishing_spot", "gather.tool.further"),
            ""
        );
        assert_eq!(text_at(&defs, "npc.fishing_spot", "gather.level"), "");
        assert_eq!(text_at(&defs, "npc.fishing_spot", "gather"), "");
    }

    #[test]
    fn every_shipped_skill_has_a_blurb_and_a_picture() {
        let defs = shipped();
        let looks = skill_looks(&defs);
        assert_eq!(looks.len(), defs.stats.len());
        for skill in looks {
            assert!(!skill.about.is_empty(), "{} has no about", skill.name);
            assert!(!skill.icon.is_empty(), "{} has no icon", skill.name);
        }
    }

    #[test]
    fn a_skill_declared_in_data_alone_is_listed_with_what_it_says() {
        let mut defs = shipped();
        let mut added: StatDef = defs.stats["stat.fishing"].clone();
        added.name = "Foraging".into();
        added.data = [("about", "Pick what grows."), ("gather", "Forage")]
            .into_iter()
            .map(|(k, v)| (k.to_string(), DataValue::Text(v.to_string())))
            .collect();
        defs.stats.insert("stat.foraging".into(), added);
        let looks = skill_looks(&defs);
        let found = looks.iter().find(|s| s.name == "Foraging").unwrap();
        let expected = SkillLook {
            name: "Foraging",
            about: "Pick what grows.",
            icon: "",
            gather: "Forage",
            make: "",
        };
        assert_eq!(found, &expected);
    }
}
