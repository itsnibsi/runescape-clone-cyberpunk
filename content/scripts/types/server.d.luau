-- The server script API. Written by `content-check --write`; do not edit.

export type ItemKey = "item.armour_plate" | "item.armour_vest" | "item.bin_lid" | "item.burnt_fish" | "item.cage_pot" | "item.canvas_pack" | "item.capacitor_bank" | "item.charge_cell" | "item.coil_winding" | "item.cooked_brinefin" | "item.cooked_canal_fish" | "item.cooked_ditch_crab" | "item.cooked_eel" | "item.cooked_lamp_eel" | "item.cooked_mudcarp" | "item.cooked_old_sturgeon" | "item.cooked_pond_ray" | "item.cooked_silverfin" | "item.cooked_sluice_catfish" | "item.cooked_trench_ray" | "item.cooked_underpass_pike" | "item.copper_wire" | "item.crossing_deed" | "item.cutting_torch" | "item.drift_trawl" | "item.drive_unit" | "item.eel_trap" | "item.empty_tin" | "item.fabricators_apron" | "item.field_coil" | "item.fish_net" | "item.fish_oil" | "item.fish_tin" | "item.gear_set" | "item.gnawed_bone" | "item.grip_brace" | "item.hand_line" | "item.hard_hat" | "item.heavy_cell" | "item.hydraulic_spreader" | "item.logic_board" | "item.logic_module" | "item.longline_rig" | "item.nail_gun" | "item.nails" | "item.panel_cell" | "item.pipe_length" | "item.pipe_wrench" | "item.plank" | "item.plate_helm" | "item.power_pack" | "item.pry_bar" | "item.rag" | "item.ration_bar" | "item.raw_brinefin" | "item.raw_canal_fish" | "item.raw_ditch_crab" | "item.raw_eel" | "item.raw_lamp_eel" | "item.raw_mudcarp" | "item.raw_old_sturgeon" | "item.raw_pond_ray" | "item.raw_silverfin" | "item.raw_sluice_catfish" | "item.raw_trench_ray" | "item.raw_underpass_pike" | "item.riveted_vest" | "item.scrap_steel" | "item.scrip" | "item.sealed_core" | "item.service_tag" | "item.servo_actuator" | "item.servo_motor" | "item.shiv" | "item.spent_cell" | "item.spring_steel" | "item.thermal_lance" | "item.tinned_lamp_eel" | "item.tinned_old_sturgeon" | "item.tinned_silverfin" | "item.tinned_sluice_catfish" | "item.turbine_blade" | "item.vibro_blade" | "item.violation_notice" | "item.welding_mask" | "item.work_gloves"
export type NpcKey = "npc.acres_chair" | "npc.acres_clerk" | "npc.acres_grocer" | "npc.acres_guard" | "npc.acres_nurse" | "npc.acres_platform_warden" | "npc.acres_resident" | "npc.bank_clerk_odile" | "npc.canal_fisher" | "npc.city_busker" | "npc.city_child" | "npc.city_clerk" | "npc.city_commuter" | "npc.city_cook" | "npc.city_fixer" | "npc.city_medic" | "npc.city_porter" | "npc.city_resident" | "npc.city_runner" | "npc.city_suit" | "npc.city_sweeper" | "npc.city_tailor" | "npc.city_teller" | "npc.city_tenant" | "npc.city_toolman" | "npc.city_warden" | "npc.city_watcher" | "npc.clinic_medic" | "npc.coke_foreman" | "npc.cokeworks_hand" | "npc.cooling_pond" | "npc.deep_water" | "npc.dockhand_mara" | "npc.eel_run" | "npc.feral_dog" | "npc.fishing_spot" | "npc.flooded_atrium" | "npc.flooded_underpass" | "npc.grainhold_banker" | "npc.grainhold_cook" | "npc.grainhold_doctor" | "npc.grainhold_farmhand" | "npc.grainhold_hauler" | "npc.grainhold_panel_picker" | "npc.grainhold_seedkeeper" | "npc.grainhold_sheep_a" | "npc.grainhold_sheep_b" | "npc.grainhold_sheep_c" | "npc.grainhold_sheep_d" | "npc.grainhold_shepherd" | "npc.grainhold_shopkeeper" | "npc.grainhold_siding_keeper" | "npc.grainhold_weigher" | "npc.hauler" | "npc.line_passenger" | "npc.lock_pool" | "npc.market_clerk" | "npc.market_cutter" | "npc.market_dog" | "npc.market_medic" | "npc.market_porter" | "npc.market_resident" | "npc.market_shopper" | "npc.market_trader_cloth" | "npc.market_trader_food" | "npc.market_trader_parts" | "npc.market_trader_tools" | "npc.model_home_hostess" | "npc.outfall" | "npc.scavenger" | "npc.settling_basin" | "npc.shopkeeper_bel" | "npc.signal_watcher" | "npc.silt_shoal" | "npc.slag_rat" | "npc.stationmaster_ostrik" | "npc.sunken_trench" | "npc.tide_gate" | "npc.yard_guard" | "npc.yard_shunter"
export type ObjectKey = "object.ad_screen" | "object.armoured_hulk" | "object.cable_spool" | "object.city_billboard" | "object.city_terminal" | "object.city_vending" | "object.coke_slag" | "object.combine_wreck" | "object.combiner" | "object.cookfire" | "object.crane_carcass" | "object.dead_transformer" | "object.derailed_wagon" | "object.filing_cabinet" | "object.gearbox_pile" | "object.ladder_down" | "object.ladder_up" | "object.manhole" | "object.panel_stack" | "object.sealed_hulk" | "object.server_stack" | "object.slag_heap" | "object.stairs_down" | "object.stairs_up" | "object.station_acres" | "object.station_array" | "object.station_city" | "object.station_cokeworks" | "object.station_grainhold" | "object.station_junction" | "object.station_last_siding" | "object.substation_cabinet" | "object.teller_window" | "object.terminal" | "object.tractor_wreck" | "object.turbine_casing" | "object.vending_machine" | "object.workbench" | "object.wreck_truck"
export type Actor = { id: number, kind: string, name: string, x: number, y: number, level: number,
    message: (self: Actor, text: string) -> (),
    has: (self: Actor, item: ItemKey, count: number?, container: string?) -> boolean,
    level_of: (self: Actor, stat: "stat.attack" | "stat.constitution" | "stat.cooking" | "stat.defence" | "stat.fabrication" | "stat.fishing" | "stat.ranged" | "stat.salvaging" | "stat.strength") -> number,
    var: (self: Actor, key: string) -> any,
    set_var: (self: Actor, key: string, value: any) -> () }
export type Player = Actor
export type Option = { text: string, locked: string? }
-- A handle names a thing; it is never the thing. A placed object has `id` 0 and says where it stands.
export type Handle = { id: number, kind: string, def: string, name: string }
export type Placed = { id: number, kind: string, def: string, name: string, x: number, y: number, level: number, rot: number, width: number, length: number }
export type Event = { actor: Actor, target: Handle, option: string, key: string }
export type SwingEvent = { actor: Handle, target: Handle, option: string, key: string }
export type HitEvent = { target: Handle, source: Handle, amount: number, key: string }
export type DealEvent = { actor: Actor, target: Handle, amount: number, tick: number, key: string }
export type EatEvent = { actor: Actor, food: string, heal: number, key: string }
export type WorkEvent = { actor: Actor, target: Handle | Placed, option: string, key: string }
export type ObjectEvent = { actor: Actor, target: Placed, option: string, key: string }
export type InterruptEvent = { actor: Actor, reason: string, key: string }

declare function on_npc(npc: NpcKey | "*", option: string, run: (event: Event) -> ()): ()
declare function on_object(object: ObjectKey | "*", option: string, run: (event: ObjectEvent) -> ()): ()
declare function on_event(key: string, run: (event: any) -> ()): ()
declare on_formula: ((name: "combat_level", run: (number, number, number, number, number) -> number) -> ()) & ((name: "hit_chance", run: (number, number, number, number) -> number) -> ()) & ((name: "max_hit", run: (number, number) -> number) -> ())
declare function wait_until(check: () -> boolean): boolean
declare function random(low: number, high: number?): number
declare function chance(permille: number): boolean
declare function add_xp(stat: "stat.attack" | "stat.constitution" | "stat.cooking" | "stat.defence" | "stat.fabrication" | "stat.fishing" | "stat.ranged" | "stat.salvaging" | "stat.strength", amount: number): ()
declare hp: {
    get: (target: Handle | number) -> number,
    max: (target: Handle | number) -> number,
    heal: (target: Handle | number, amount: number) -> number,
    strike: (target: Handle | number, amount: number, kind: ("hit" | "miss" | "sure")?) -> number }
declare function combat_stat(target: Handle | number, stat: "attack" | "strength" | "defence" | "accuracy" | "damage" | "armour" | "speed" | "boost" | "range"): number
declare function take_sure(): boolean
declare function take_shot(target: Handle | number): boolean
declare function ability(option: string, name: "accuracy" | "hits" | "hit" | "bleed_percent" | "bleed_beats" | "stun", index: number?): number
declare function afflict(target: Handle | number, kind: "bleed" | "stun", first: number, second: number?): ()
declare function move_to(x: number, y: number, level: number): boolean
declare function level_of(stat: "stat.attack" | "stat.constitution" | "stat.cooking" | "stat.defence" | "stat.fabrication" | "stat.fishing" | "stat.ranged" | "stat.salvaging" | "stat.strength"): number
declare function on_npc_timer(npc: NpcKey, name: string, beats: { number }, run: () -> ()): ()
declare function relocate(): boolean
declare function fit_implant(item: ItemKey): boolean
declare function remove_implant(item: ItemKey): boolean
declare function recharge(): boolean
declare function charge(): number
declare function say(text: string): ()
declare function options(first: string | Option, ...: string | Option): number
declare function message(text: string): ()
declare function wait_ticks(ticks: number): ()
declare function def(key: string): { key: string, name: string?, [string]: any }
declare function all(kind: string): { string }
declare function has(item: ItemKey, count: number?, container: "container.inventory" | "container.bank" | "container.equipment" | "container.implants"?): boolean
declare function owns(item: ItemKey): boolean
declare function room(item: ItemKey): boolean
declare function tool(item: ItemKey): boolean
declare function animate(kind: "work"): ()
declare function exchange(trade: { take: { [ItemKey]: number }?, give: { [ItemKey]: number }?, container: "container.inventory" | "container.bank"? }): boolean
declare var: ((key: "var.coke_jobs" | "var.combat_style" | "var.crossing" | "var.mara_errand" | "var.mara_told" | "var.model_home" | "var.playtime" | "var.record_felled" | "var.record_gathered" | "var.record_knocked_out" | "var.record_made") -> number)
declare set_var: ((key: "var.coke_jobs" | "var.combat_style" | "var.crossing" | "var.mara_errand" | "var.mara_told" | "var.model_home" | "var.playtime" | "var.record_felled" | "var.record_gathered" | "var.record_knocked_out" | "var.record_made", value: number) -> ())
declare Stage: { crossing: { appealing: number, deed_traced: number, fine_paid: number, fined: number, handed_over: number, kept: number, not_started: number }, errand: { asked: number, done: number, not_started: number, plank_given: number } }
