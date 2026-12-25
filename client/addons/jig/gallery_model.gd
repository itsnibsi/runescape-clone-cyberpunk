@tool
extends RefCounted
## The UI tab's logic, apart from its controls so it can be tested without an editor: grouping and searching the
## gallery's states, and the messages the tab and the stage (`scripts/gallery/gallery.gd`) send each other.

## The debugger channel's prefix. The tab sends `jig_gallery:<command>`; the stage answers `jig_gallery:<report>`.
const CHANNEL := "jig_gallery"
## Tab to stage.
const CMD_STATE := "state"  # [name]
const CMD_ALL := "all"  # []
const CMD_RESTART := "restart"  # []
const CMD_PAUSE := "pause"  # [bool]
const CMD_STEP := "step"  # []
const CMD_SPEED := "speed"  # [float]
const CMD_REDUCED := "reduced_motion"  # [bool]
const CMD_SHEET := "sheet"  # [absolute .png path]
## Stage to tab.
const REP_STATES := "states"  # [[name, ...]] once the stage is ready
const REP_BROKEN := "broken"  # [[name, ...]] states that did not build in the last All at once or sheet
const REP_RESTARTED := "restarted"  # [what was rebuilt]
const REP_SHEET := "sheet_done"  # [path, ok]

const SPEEDS := [0.25, 0.5, 1.0, 2.0]

## The panel family a state belongs to: "Inventory: full, smallest window" -> "Inventory".
static func group_of(state_name: String) -> String:
	return state_name.get_slice(":", 0).strip_edges()

## `names` that contain every word of `query` (any case), in their order.
static func filter(names: Array, query: String) -> Array:
	var words: Array = Array(query.to_lower().split(" ", false))
	return names.filter(func(n: String) -> bool:
		var low := n.to_lower()
		return words.all(func(w: String) -> bool: return w in low))

## `[{group, names}]` in the order groups first appear.
static func grouped(names: Array) -> Array:
	var out := []
	var at := {}
	for n: String in names:
		var g := group_of(n)
		if not at.has(g):
			at[g] = out.size()
			out.append({"group": g, "names": []})
		out[at[g]].names.append(n)
	return out

## The tab's list rows: a header row per group (`name` empty, so not selectable) and a row per state.
## `[{text, name, header}]`; `broken` marks the states that failed to build.
static func rows(names: Array, query: String, broken: Array, collapsed := {}) -> Array:
	var out := []
	for g: Dictionary in grouped(filter(names, query)):
		out.append({"text": "%s (%d)" % [g.group, g.names.size()], "name": "", "header": true})
		if collapsed.get(g.group, false):
			continue
		for n: String in g.names:
			out.append({"text": ("x  " if n in broken else "    ") + n, "name": n, "header": false})
	return out

## The state to show after `name` in the list as filtered, wrapping; "" if none.
static func neighbour(names: Array, query: String, name: String, step: int) -> String:
	var list := filter(names, query)
	if list.is_empty():
		return ""
	var at := list.find(name)
	return list[(at + step) % list.size()] if at >= 0 else list[0 if step > 0 else list.size() - 1]

## Godot's own message name for a channel command.
static func message(command: String) -> String:
	return "%s:%s" % [CHANNEL, command]

static func speed_label(speed: float) -> String:
	return "%sx" % str(speed)

## The panel script behind each group of states. Any other group (a crafting station's name) is the make panel.
const PANELS := {
	"Inventory": "res://scripts/ui/inventory_panel.gd",
	"Equipment": "res://scripts/ui/equipment_panel.gd",
	"Skills": "res://scripts/ui/skills_panel.gd",
	"Bank": "res://scripts/ui/bank_panel.gd",
	"Shop": "res://scripts/ui/shop_panel.gd",
	"Dialogue": "res://scripts/ui/dialogue_panel.gd",
	"Messages": "res://scripts/chat_box.gd",
	"Character": "res://scripts/ui/character_panel.gd",
	"Journal": "res://scripts/ui/journal_panel.gd",
	"Tracker": "res://scripts/ui/tracker_panel.gd",
	"Quests": "res://scripts/ui/quest_book.gd",
	"Quest card": "res://scripts/ui/quest_card.gd",
	"Level card": "res://scripts/ui/level_card.gd",
	"Banner": "res://scripts/ui/banner.gd",
	"Combat": "res://scripts/ui/combat_panel.gd",
	"Enemy plate": "res://scripts/ui/combat_hud.gd",
	"Departures": "res://scripts/ui/departures_panel.gd",
	"Help": "res://scripts/ui/help_panel.gd",
}
const FALLBACK_PANEL := "res://scripts/ui/make_panel.gd"

static func script_for(state_name: String) -> String:
	return PANELS.get(group_of(state_name), FALLBACK_PANEL)
