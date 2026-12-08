-- The server script API. Written by `content-check --write`; do not edit.

type ItemKey = "item.bin_lid" | "item.canvas_pack" | "item.copper_wire" | "item.empty_tin" | "item.hard_hat" | "item.pipe_wrench" | "item.plank" | "item.rag" | "item.ration_bar" | "item.raw_canal_fish" | "item.scrap_steel" | "item.scrip" | "item.spent_cell" | "item.work_gloves"
type NpcKey = "npc.bank_clerk_odile" | "npc.canal_fisher" | "npc.clinic_medic" | "npc.dockhand_mara" | "npc.hauler" | "npc.shopkeeper_bel" | "npc.signal_watcher" | "npc.stationmaster_ostrik"

declare function on_npc(npc: NpcKey, option: string, run: (player: { name: string }) -> ()): ()
declare function say(text: string): ()
declare function options(first: string, ...: string): number
declare function message(text: string): ()
declare function has(item: ItemKey, count: number?): boolean
declare function exchange(trade: { take: { [ItemKey]: number }?, give: { [ItemKey]: number }? }): boolean
declare var: ((key: "var.mara_errand" | "var.mara_told") -> number)
declare set_var: ((key: "var.mara_errand" | "var.mara_told", value: number) -> ())
