//! `server.d.luau`: the script API as `luau-lsp` sees it, with the content keys spelled out so that a misspelled one
//! is a type error. Written by `content-check`.

use shared::content::{Content, VarValue};
use shared::skills::Skill;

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
    let skills: Vec<String> = Skill::ALL.iter().map(|s| s.name().to_lowercase()).collect();
    let skills = union(skills.iter());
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
    format!(
        r#"-- The server script API. Written by `content-check --write`; do not edit.

export type ItemKey = {items}
export type NpcKey = {npcs}
export type ObjectKey = {objects}
export type Player = {{ name: string, x: number, y: number, level: number }}
export type Option = {{ text: string, locked: string? }}
export type Placed = {{ x: number, y: number, level: number, rot: number, width: number, length: number }}

declare function on_npc(npc: NpcKey, option: string, run: (player: Player) -> ()): ()
declare function on_object(object: ObjectKey, option: string, run: (player: Player, object: Placed) -> ()): ()
declare function move_to(x: number, y: number, level: number): boolean
declare function level_of(skill: {skills}): number
declare function on_npc_timer(npc: NpcKey, name: string, beats: {{ number }}, run: () -> ()): ()
declare function relocate(): boolean
declare function fit_implant(item: ItemKey): boolean
declare function remove_implant(item: ItemKey): boolean
declare function fitted(item: ItemKey): boolean
declare function recharge(): boolean
declare function charge(): number
declare function say(text: string): ()
declare function options(first: string | Option, ...: string | Option): number
declare function message(text: string): ()
declare function wait_ticks(ticks: number): ()
declare function def(key: string): {{ key: string, name: string?, [string]: any }}
declare function all(kind: string): {{ string }}
declare function has(item: ItemKey, count: number?): boolean
declare function owns(item: ItemKey): boolean
declare function exchange(trade: {{ take: {{ [ItemKey]: number }}?, give: {{ [ItemKey]: number }}? }}): boolean
declare var: {}
declare set_var: {}
declare Stage: {stages}
"#,
        read.join(" & "),
        write.join(" & "),
    )
}
