## What an area holds, sorted into groups and filtered by a search text, for the hierarchy dock. No editor classes, so it
## is tested headless. It only reads: edits go through `Ops`.

const TileSpace := preload("res://scripts/tile_space.gd")
const MapObject := preload("res://addons/map_export/nodes/map_object.gd")
const MapGround := preload("res://addons/map_export/nodes/map_ground.gd")
const MapHill := preload("res://addons/map_export/nodes/map_hill.gd")
const MapPaint := preload("res://addons/map_export/nodes/map_paint.gd")
const MapLevel := preload("res://addons/map_export/nodes/map_level.gd")
const MapNpcSpawn := preload("res://addons/map_export/nodes/map_npc_spawn.gd")
const MapPlayerSpawn := preload("res://addons/map_export/nodes/map_player_spawn.gd")
const MapItemSpawn := preload("res://addons/map_export/nodes/map_item_spawn.gd")
const MapWaypoint := preload("res://addons/map_export/nodes/map_waypoint.gd")

const GROUPS: Array[String] = ["Terrain", "Buildings", "Props", "NPCs", "Interactables", "Spawns", "Navigation"]

## Object categories that make up a building rather than furniture.
const BUILDING_CATEGORIES: Array[String] = ["buildings", "walls", "fences", "station", "levels"]

## The group of a node of `kind` (its script's file name without `map_`, as `collect` names it). `category` and
## `interactable` only matter for an object.
static func group_of(kind: String, category := "", interactable := false) -> String:
	match kind:
		"ground", "hill", "paint", "level":
			return "Terrain"
		"npc_spawn":
			return "NPCs"
		"player_spawn", "item_spawn":
			return "Spawns"
		"waypoint":
			return "Navigation"
	if interactable:
		return "Interactables"
	return "Buildings" if category in BUILDING_CATEGORIES else "Props"

## Every piece of the area as `{node, kind, key, name, tile, rot, group}`, in tree order. `describe` maps an object key to
## `{name, category, interactable}`; an unknown key gets empty fields and so lands in Props.
static func collect(area: Node, describe: Callable) -> Array:
	var out: Array = []
	_walk(area, Transform3D.IDENTITY, area, describe, out)
	return out

## The entries that match `filter` (every word must appear in the key, name, kind or group, ignoring case) and are
## not in `hidden`, as `{group: [entry]}` with groups in `GROUPS` order and empty groups left out.
static func build(entries: Array, filter := "", hidden: Array = []) -> Array:
	var words := filter.to_lower().split(" ", false)
	var buckets := {}
	for entry: Dictionary in entries:
		if entry.group in hidden or not _matches(entry, words):
			continue
		if not buckets.has(entry.group):
			buckets[entry.group] = []
		buckets[entry.group].append(entry)
	var out: Array = []
	for group in GROUPS:
		if buckets.has(group):
			out.append({"group": group, "entries": buckets[group]})
	return out

static func _matches(entry: Dictionary, words: PackedStringArray) -> bool:
	if words.is_empty():
		return true
	var text := ("%s %s %s %s" % [entry.key, entry.name, entry.kind, entry.group]).to_lower()
	for word in words:
		if not text.contains(word):
			return false
	return true

static func _kind_of(script: Script) -> String:
	if script == MapObject:
		return "object"
	if script == MapGround:
		return "ground"
	if script == MapHill:
		return "hill"
	if script == MapPaint:
		return "paint"
	if script == MapLevel:
		return "level"
	if script == MapNpcSpawn:
		return "npc_spawn"
	if script == MapPlayerSpawn:
		return "player_spawn"
	if script == MapItemSpawn:
		return "item_spawn"
	if script == MapWaypoint:
		return "waypoint"
	return ""

static func _walk(node: Node, parent: Transform3D, area: Node, describe: Callable, out: Array) -> void:
	var here := parent
	if node != area and node is Node3D:
		here = parent * (node as Node3D).transform
	var kind := _kind_of(node.get_script()) if node != area else ""
	if not kind.is_empty() and (node.owner == null or node.owner == area):
		var key: String = node.key if "key" in node else ""
		var info := {"name": "", "category": "", "interactable": false}
		if kind == "object":
			info.merge(describe.call(key), true)
		out.append({"node": node, "kind": kind, "key": key,
			"name": info.name if not str(info.name).is_empty() else str(node.name),
			"tile": TileSpace.to_tile(here.origin),
			"rot": posmod(roundi(atan2(-here.basis.x.z, here.basis.x.x) / (PI / 2.0)), 4),
			"group": group_of(kind, info.category, info.interactable)})
	for child in node.get_children():
		_walk(child, here, area, describe, out)
