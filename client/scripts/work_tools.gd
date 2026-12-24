extends RefCounted
## What a person holds while working. Which tool a job takes is in the content of the thing worked, as
## `data.gather.tool`: this is the one place GDScript knows those words. Nothing here but what is seen.

const Life := preload("res://scripts/life.gd")
const Tools := preload("res://scripts/life_tools.gd")
const TileSpace := preload("res://scripts/tile_space.gd")
const PATH := "gather.tool"
## Item key -> [pose of `life_shapes.gd`, what is in the hands].
const HELD := {"item.hand_line": ["fish", "rod"], "item.longline_rig": ["fish", "rod"]}
## How far outside an object's box the tile worked at may lie, in metres.
const REACH := 0.6

var _character: Node3D
var _tool := ""
var _prop: Node3D

func setup(character: Node3D) -> void:
	_character = character

## The tool that working at the tile `at` takes, "" for none.
static func tool_at(world: Node3D, at: Vector2) -> String:
	if world._library == null:
		return ""
	for id: int in world.npcs:
		if world.conn.entity_position(id).distance_to(at) < 0.6:
			var found: String = world._library.data_text(world.npcs[id].get("key", ""), PATH)
			if not found.is_empty():
				return found
	var point := TileSpace.to_world(at)
	for target: Dictionary in world.map.targets():
		if target.kind != "object":
			continue
		var box: AABB = (target.bounds as AABB).grow(REACH)
		if point.x >= box.position.x and point.x <= box.end.x and point.z >= box.position.z and point.z <= box.end.z:
			var found: String = world._library.data_text(target.key, PATH)
			if not found.is_empty():
				return found
	return ""

## Work with `tool` (an item key); "" or a tool with nothing to show puts the hands back.
func take(tool: String) -> void:
	if tool == _tool:
		return
	drop()
	_tool = tool if HELD.has(tool) else ""

## Work is over, or was broken off.
func drop() -> void:
	if _tool.is_empty():
		return
	_tool = ""
	_put_away()
	_character.unpose()

## What is in the hands right now, "" for nothing.
func holding() -> String:
	return HELD[_tool][1] if _prop != null else ""

## Call every frame. Walking puts it away.
func tick(moving: bool) -> void:
	if _tool.is_empty():
		return
	var skeleton: Skeleton3D = _character.skeleton()
	if moving or skeleton == null:
		_put_away()
		return
	var held: Array = HELD[_tool]
	if not _character.posed():
		if not _character.pose(held[0], 0.0, Vector3.ZERO, Life.HEIGHTS.get(held[0], 1.86), 1.0, 0.0):
			return
	if _prop == null:
		_prop = Life._make(held[1])
		_prop.visible = false
		skeleton.add_child(_prop)
		_character.empty_handed = true
	var right := skeleton.get_bone_global_pose(skeleton.find_bone("Wrist.R"))
	var left := skeleton.get_bone_global_pose(skeleton.find_bone("Wrist.L"))
	Tools.hold(_prop, held[1], right.origin + right.basis.y.normalized() * 0.07,
			left.origin + left.basis.y.normalized() * 0.07)

func _put_away() -> void:
	if _prop != null:
		_prop.queue_free()
		_prop = null
		_character.empty_handed = false
