-- The server script API. Written by `content-check --write`; do not edit.

type ItemKey = "item.bin_lid" | "item.burnt_fish" | "item.canvas_pack" | "item.cooked_canal_fish" | "item.cooked_eel" | "item.cooked_mudcarp" | "item.copper_wire" | "item.eel_trap" | "item.empty_tin" | "item.gnawed_bone" | "item.hand_line" | "item.hard_hat" | "item.pipe_wrench" | "item.plank" | "item.pry_bar" | "item.rag" | "item.ration_bar" | "item.raw_canal_fish" | "item.raw_eel" | "item.raw_mudcarp" | "item.scrap_steel" | "item.scrip" | "item.shiv" | "item.spent_cell" | "item.spring_steel" | "item.welding_mask" | "item.work_gloves"
type NpcKey = "npc.bank_clerk_odile" | "npc.canal_fisher" | "npc.clinic_medic" | "npc.deep_water" | "npc.dockhand_mara" | "npc.eel_run" | "npc.feral_dog" | "npc.fishing_spot" | "npc.hauler" | "npc.shopkeeper_bel" | "npc.signal_watcher" | "npc.stationmaster_ostrik"

declare function on_npc(npc: NpcKey, option: string, run: (player: { name: string }) -> ()): ()
declare function on_npc_timer(npc: NpcKey, name: string, beats: { number }, run: () -> ()): ()
declare function relocate(): boolean
declare function say(text: string): ()
declare function options(first: string, ...: string): number
declare function message(text: string): ()
declare function has(item: ItemKey, count: number?): boolean
declare function exchange(trade: { take: { [ItemKey]: number }?, give: { [ItemKey]: number }? }): boolean
declare var: ((key: "var.mara_errand" | "var.mara_told") -> number)
declare set_var: ((key: "var.mara_errand" | "var.mara_told", value: number) -> ())
