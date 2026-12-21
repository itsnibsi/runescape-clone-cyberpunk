-- The server script API. Written by `content-check --write`; do not edit.

export type ItemKey = "item.bin_lid" | "item.burnt_fish" | "item.canvas_pack" | "item.charge_cell" | "item.cooked_canal_fish" | "item.cooked_eel" | "item.cooked_mudcarp" | "item.copper_wire" | "item.crossing_deed" | "item.eel_trap" | "item.empty_tin" | "item.gnawed_bone" | "item.grip_brace" | "item.hand_line" | "item.hard_hat" | "item.nail_gun" | "item.nails" | "item.pipe_length" | "item.pipe_wrench" | "item.plank" | "item.pry_bar" | "item.rag" | "item.ration_bar" | "item.raw_canal_fish" | "item.raw_eel" | "item.raw_mudcarp" | "item.scrap_steel" | "item.scrip" | "item.service_tag" | "item.shiv" | "item.spent_cell" | "item.spring_steel" | "item.violation_notice" | "item.welding_mask" | "item.work_gloves"
export type NpcKey = "npc.acres_chair" | "npc.acres_clerk" | "npc.acres_grocer" | "npc.acres_guard" | "npc.acres_nurse" | "npc.acres_platform_warden" | "npc.acres_resident" | "npc.bank_clerk_odile" | "npc.canal_fisher" | "npc.city_busker" | "npc.city_child" | "npc.city_clerk" | "npc.city_commuter" | "npc.city_cook" | "npc.city_fixer" | "npc.city_medic" | "npc.city_porter" | "npc.city_resident" | "npc.city_runner" | "npc.city_suit" | "npc.city_sweeper" | "npc.city_tailor" | "npc.city_teller" | "npc.city_tenant" | "npc.city_toolman" | "npc.city_warden" | "npc.city_watcher" | "npc.clinic_medic" | "npc.coke_foreman" | "npc.cokeworks_hand" | "npc.deep_water" | "npc.dockhand_mara" | "npc.eel_run" | "npc.feral_dog" | "npc.fishing_spot" | "npc.grainhold_banker" | "npc.grainhold_cook" | "npc.grainhold_doctor" | "npc.grainhold_farmhand" | "npc.grainhold_hauler" | "npc.grainhold_panel_picker" | "npc.grainhold_seedkeeper" | "npc.grainhold_sheep_a" | "npc.grainhold_sheep_b" | "npc.grainhold_sheep_c" | "npc.grainhold_sheep_d" | "npc.grainhold_shepherd" | "npc.grainhold_shopkeeper" | "npc.grainhold_siding_keeper" | "npc.grainhold_weigher" | "npc.hauler" | "npc.line_passenger" | "npc.market_clerk" | "npc.market_cutter" | "npc.market_dog" | "npc.market_medic" | "npc.market_porter" | "npc.market_resident" | "npc.market_shopper" | "npc.market_trader_cloth" | "npc.market_trader_food" | "npc.market_trader_parts" | "npc.market_trader_tools" | "npc.model_home_hostess" | "npc.scavenger" | "npc.shopkeeper_bel" | "npc.signal_watcher" | "npc.slag_rat" | "npc.stationmaster_ostrik" | "npc.yard_guard" | "npc.yard_shunter"
export type ObjectKey = "object.ad_screen" | "object.cable_spool" | "object.city_billboard" | "object.city_terminal" | "object.city_vending" | "object.coke_slag" | "object.combine_wreck" | "object.combiner" | "object.cookfire" | "object.derailed_wagon" | "object.filing_cabinet" | "object.ladder_down" | "object.ladder_up" | "object.manhole" | "object.panel_stack" | "object.slag_heap" | "object.stairs_down" | "object.stairs_up" | "object.station_acres" | "object.station_array" | "object.station_city" | "object.station_cokeworks" | "object.station_grainhold" | "object.station_junction" | "object.station_last_siding" | "object.teller_window" | "object.terminal" | "object.tractor_wreck" | "object.vending_machine" | "object.workbench" | "object.wreck_truck"
export type Player = { name: string, x: number, y: number, level: number }
export type Option = { text: string, locked: string? }
export type Placed = { x: number, y: number, level: number, rot: number, width: number, length: number }

declare function on_npc(npc: NpcKey, option: string, run: (player: Player) -> ()): ()
declare function on_object(object: ObjectKey, option: string, run: (player: Player, object: Placed) -> ()): ()
declare function move_to(x: number, y: number, level: number): boolean
declare function level_of(skill: "salvaging" | "fabrication" | "fishing" | "cooking" | "attack" | "strength" | "defence" | "constitution" | "ranged"): number
declare function on_npc_timer(npc: NpcKey, name: string, beats: { number }, run: () -> ()): ()
declare function relocate(): boolean
declare function fit_implant(item: ItemKey): boolean
declare function remove_implant(item: ItemKey): boolean
declare function fitted(item: ItemKey): boolean
declare function recharge(): boolean
declare function charge(): number
declare function say(text: string): ()
declare function options(first: string | Option, ...: string | Option): number
declare function message(text: string): ()
declare function has(item: ItemKey, count: number?): boolean
declare function owns(item: ItemKey): boolean
declare function exchange(trade: { take: { [ItemKey]: number }?, give: { [ItemKey]: number }? }): boolean
declare var: ((key: "var.coke_jobs" | "var.combat_style" | "var.crossing" | "var.mara_errand" | "var.mara_told" | "var.model_home" | "var.playtime" | "var.record_felled" | "var.record_gathered" | "var.record_knocked_out" | "var.record_made") -> number)
declare set_var: ((key: "var.coke_jobs" | "var.combat_style" | "var.crossing" | "var.mara_errand" | "var.mara_told" | "var.model_home" | "var.playtime" | "var.record_felled" | "var.record_gathered" | "var.record_knocked_out" | "var.record_made", value: number) -> ())
declare Stage: { crossing: { appealing: number, deed_traced: number, fine_paid: number, fined: number, handed_over: number, kept: number, not_started: number }, errand: { asked: number, done: number, not_started: number, plank_given: number } }
