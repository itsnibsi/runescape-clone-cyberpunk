//! `server.d.luau`: the script API as `luau-lsp` sees it, with the content keys spelled out so that a misspelled one
//! is a type error. Written by `content-check`.

use super::{Content, VarValue};

/// A pure function the engine asks of scripts when Rust needs the answer at once (`ScriptHost::formula`), not by
/// event: it takes whole numbers, returns one, and may not wait, ask or roll dice.
pub struct Formula {
    pub name: &'static str,
    /// How many numbers it takes.
    pub args: usize,
    /// What it answers, for the typings.
    pub about: &'static str,
}

/// Every formula the engine may ask for. `content-check` fails when shipped scripts leave one unbound.
pub const FORMULAS: &[Formula] = &[
    Formula {
        name: "gather_chance",
        args: 4,
        about: "chance at the level needed, chance well above it, the player's level, the level needed: percent",
    },
    Formula {
        name: "burn_chance",
        args: 4,
        about: "chance at the level needed, the level nothing burns from, the player's level, the level needed: percent",
    },
    Formula {
        name: "combat_level",
        args: 5,
        about: "attack, strength, defence, constitution, ranged levels: one number for how dangerous a fighter is",
    },
    Formula {
        name: "implant_capacity",
        args: 1,
        about: "a Constitution level: the most implant load that can be fitted",
    },
    Formula {
        name: "hit_chance",
        args: 4,
        about: "attack level, accuracy, defence level, armour: the chance in thousandths that an attack lands",
    },
    Formula {
        name: "buy_price",
        args: 1,
        about: "an item's value: what a shop asks for one",
    },
    Formula {
        name: "sell_price",
        args: 1,
        about: "an item's value: what a shop pays for one",
    },
    Formula {
        name: "buy_back_price",
        args: 2,
        about: "an item's value, the counter's times: what a buy-back counter asks for one",
    },
    Formula {
        name: "kill_credit",
        args: 3,
        about: "damage somebody did, the creature's full health, tiles they are from where it fell: 1 if the kill counts for them",
    },
    Formula {
        name: "max_hit",
        args: 2,
        about: "strength level, weapon damage: the largest ordinary hit",
    },
    Formula {
        name: "style_bonus",
        args: 3,
        about: "a combat style, how far the weapon shoots (0 for melee), what is asked (0 Attack or Ranged, 1 Strength, 2 Defence, 3 beats faster, 4 tiles further): what the style adds",
    },
];

/// Where the typings live, under the content folder.
pub const TYPINGS_FILE: &str = "scripts/types/server.d.luau";

/// `"a" | "b"`, or `string` when there are none.
fn union<'a>(keys: impl Iterator<Item = &'a String>) -> String {
    let quoted: Vec<String> = keys.map(|key| format!("\"{key}\"")).collect();
    if quoted.is_empty() {
        "string".into()
    } else {
        quoted.join(" | ")
    }
}

/// The text of the typings for this content.
pub fn definitions(content: &Content) -> String {
    let defs = &content.defs;
    let items = union(defs.items.keys());
    let npcs = union(defs.npcs.keys());
    let stats = union(defs.stats.keys());
    let shops = union(defs.shops.keys());
    let objects = union(
        defs.objects
            .iter()
            .filter(|(_, d)| !d.options.is_empty())
            .map(|(k, _)| k),
    );
    let of_type = |boolean: bool| -> Vec<&String> {
        let vars = defs.vars.iter();
        vars.filter(|(_, def)| matches!(def.default, VarValue::Bool(_)) == boolean)
            .map(|(key, _)| key)
            .collect()
    };
    // One signature per type of var, so that reading an int var gives a number.
    let mut read = Vec::new();
    let mut write = Vec::new();
    for (boolean, luau) in [(false, "number"), (true, "boolean")] {
        let keys = of_type(boolean);
        if !keys.is_empty() {
            let keys = union(keys.into_iter());
            read.push(format!("((key: {keys}) -> {luau})"));
            write.push(format!("((key: {keys}, value: {luau}) -> ())"));
        }
    }
    if read.is_empty() {
        read.push("((key: never) -> number)".into());
        write.push("((key: never, value: number) -> ())".into());
    }
    // `Stage.<quest>.<name>`: the quest var's named values.
    let stages: Vec<String> = defs
        .quests
        .iter()
        .filter(|(_, quest)| !quest.stages.is_empty())
        .map(|(key, quest)| {
            let names: Vec<String> = quest
                .stages
                .keys()
                .map(|n| format!("{n}: number"))
                .collect();
            format!(
                "{}: {{ {} }}",
                key.trim_start_matches("quest."),
                names.join(", ")
            )
        })
        .collect();
    let stages = if stages.is_empty() {
        "{}".into()
    } else {
        format!("{{ {} }}", stages.join(", "))
    };
    // One signature per formula the engine may ask for, so that a wrong number of arguments is a type error.
    let formulas: Vec<String> = FORMULAS
        .iter()
        .map(|f| {
            let args = vec!["number"; f.args].join(", ");
            format!("((name: \"{}\", run: ({args}) -> number) -> ())", f.name)
        })
        .collect();
    let formulas = formulas.join(" & ");
    format!(
        r#"-- The server script API. Written by `content-check --write`; do not edit.

export type ItemKey = {items}
export type NpcKey = {npcs}
export type ShopKey = {shops}
export type ObjectKey = {objects}
export type Actor = {{ id: number, kind: string, name: string, x: number, y: number, level: number,
    message: (self: Actor, text: string) -> (),
    has: (self: Actor, item: ItemKey, count: number?, container: string?) -> boolean,
    level_of: (self: Actor, stat: {stats}) -> number,
    var: (self: Actor, key: string) -> any,
    set_var: (self: Actor, key: string, value: any) -> () }}
export type Player = Actor
export type Option = {{ text: string, locked: string? }}
-- A handle names a thing; it is never the thing. A placed object has `id` 0 and says where it stands.
export type Handle = {{ id: number, kind: string, def: string, name: string }}
export type Placed = {{ id: number, kind: string, def: string, name: string, x: number, y: number, level: number, rot: number, width: number, length: number }}
export type Event = {{ actor: Actor, target: Handle, option: string, key: string }}
export type AttackEvent = {{ actor: Handle, target: Handle, option: string, nth: number, key: string }}
export type HitEvent = {{ target: Handle, source: Handle, amount: number, key: string }}
export type DealEvent = {{ actor: Actor, target: Handle, amount: number, tick: number, key: string }}
export type FellEvent = {{ actor: Actor, target: Handle, key: string }}
export type EatEvent = {{ actor: Actor, food: string, heal: number, key: string }}
export type Gather = {{ stat: {stats}, level: number, xp: number, item: {items}, tool: {items}?, chance: {{ number }}, runs_dry: {{ one_in: number, beats: number }}?, ways: {{ [string]: Way }}? }}
export type Way = {{ count: number?, chance: {{ number }}?, turn_beats: number?, noise: number? }}
export type WorkEvent = {{ actor: Actor, target: Handle | Placed, option: string, key: string }}
export type Recipe = {{ stat: {stats}, level: number, xp: number, station: string, inputs: {{ [ItemKey]: number }}, output: ItemKey, count: number?, burns: {{ item: ItemKey, chance: number, stops: number }}? }}
export type MakeEvent = {{ actor: Actor, target: Placed, recipe: string, amount: number?, direct: boolean, key: string }}
export type ObjectEvent = {{ actor: Actor, target: Placed, option: string, key: string }}
export type TradeEvent = {{ actor: Actor, shop: ShopKey, keeper: string, item: ItemKey, amount: number?, value: number, tradeable: boolean, stock: number, buy_back: number, key: string }}
export type DeathEvent = {{ actor: Actor, key: string }}
export type AbilityEvent = {{ actor: Actor, option: string, key: string }}
export type InterruptEvent = {{ actor: Actor, reason: string, key: string }}

declare function on_npc(npc: NpcKey | "*", option: string, run: (event: Event) -> ()): ()
declare function on_object(object: ObjectKey | "*", option: string, run: (event: ObjectEvent) -> ()): ()
declare function on_event(key: string, run: (event: any) -> ()): ()
declare on_formula: {formulas}
declare function wait_until(check: () -> boolean): boolean
declare function random(low: number, high: number?): number
declare function chance(permille: number): boolean
declare function add_xp(stat: {stats}, amount: number): ()
declare hp: {{
    get: (target: Handle | number) -> number,
    max: (target: Handle | number) -> number,
    heal: (target: Handle | number, amount: number) -> number,
    strike: (target: Handle | number, amount: number, kind: ("hit" | "miss" | "sure")?) -> number }}
declare function combat_stat(target: Handle | number, stat: "attack" | "strength" | "defence" | "accuracy" | "damage" | "armour" | "speed" | "boost" | "range" | "open"): number
declare function take_sure(): boolean
declare function guard(percent: number, beats: number): ()
declare function mark(target: Handle | number, beats: number, reach: number?): ()
declare function on_mark(target: Handle | number): boolean
declare function noise(tiles: number): number
declare function players_near(tiles: number): {{ number }}
declare function players_marked(): {{ number }}
declare function go_for(target: Handle | number): boolean
declare function call_in(npc: NpcKey, count: number): number
declare function enter_instance(key: string): "ok" | "full" | "shut"
declare function leave_instance(): boolean
declare function sure(beats: number): ()
declare function take_shot(target: Handle | number): boolean
declare function ability(option: string, name: "accuracy" | "hits" | "hit" | "bleed_percent" | "bleed_beats" | "stun" | "guard_percent" | "guard_beats" | "heal" | "sure", index: number?): number
declare function afflict(target: Handle | number, kind: "bleed" | "stun", first: number, second: number?): ()
declare function move_to(x: number, y: number, level: number): boolean
declare function level_of(stat: {stats}): number
declare function on_npc_timer(npc: NpcKey, name: string, beats: {{ number }}, run: () -> ()): ()
declare function relocate(): boolean
declare function fit_implant(item: ItemKey): boolean
declare function remove_implant(item: ItemKey): boolean
declare function recharge(): boolean
declare function charge(): number
declare function say(text: string): ()
declare function options(first: string | Option, ...: string | Option): number
declare function message(text: string): ()
declare function wait_ticks(ticks: number): ()
declare function def(key: string): {{ key: string, name: string?, [string]: any }}
declare function all(kind: string): {{ string }}
declare function has(item: ItemKey, count: number?, container: "container.inventory" | "container.bank" | "container.equipment" | "container.implants"?): boolean
declare function owns(item: ItemKey): boolean
declare function room(item: ItemKey): boolean
declare function tool(item: ItemKey): boolean
declare function fits(trade: {{ take: {{ [ItemKey]: number }}?, give: {{ [ItemKey]: number }}?, container: "container.inventory" | "container.bank"? }}): boolean
declare function trade(price: number, currency: ItemKey): "ok" | "stock" | "money" | "room" | "purse" | "shelf"
declare function drop_pack(ticks: number): boolean
declare function bill(amount: number, currency: ItemKey): number
declare function open_bank(): ()
declare function open_departures(): boolean
declare function open_shop(shop: ShopKey?): boolean
-- Open the Exchange window. False if there is no Exchange here.
declare function open_exchange(): boolean
declare function animate(kind: "work"): ()
declare function exhaust(ticks: number): boolean
declare function exhausted(): boolean
declare function exchange(trade: {{ take: {{ [ItemKey]: number }}?, give: {{ [ItemKey]: number }}?, container: "container.inventory" | "container.bank"? }}): boolean
declare var: {}
declare set_var: {}
declare Stage: {stages}
"#,
        read.join(" & "),
        write.join(" & "),
    )
}
