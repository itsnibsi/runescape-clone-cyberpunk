extends RefCounted
## What a person holds while working. Which tool a job takes is in the content of the thing worked, as
## `data.gather.tool`: this is the one place GDScript knows those words. Nothing here but what is seen.

const Life := preload("res://scripts/life.gd")
const Tools := preload("res://scripts/life_tools.gd")
const TileSpace := preload("res://scripts/tile_space.gd")
const PATH := "gather.tool"
## Item key -> [pose of `life_shapes.gd`, what is in the hands].
const HELD := {"item.hand_line": ["fish", "hand_line"], "item.longline_rig": ["fish", "longline_rig"],
	"item.eel_trap": ["fish", "eel_trap"], "item.cage_pot": ["fish", "cage_pot"], "item.fish_net": ["fish", "fish_net"],
	"item.drift_trawl": ["fish", "drift_trawl"], "item.cutting_torch": ["cut", "torch"],
	"item.hydraulic_spreader": ["cut", "spreader"], "item.thermal_lance": ["cut", "lance"]}
## How long a catch drags the float under, in seconds.
const BITE := 0.7
## How far outside an object's box the tile worked at may lie, in metres.
const REACH := 0.6

var _character: Node3D
var _tool := ""
var _prop: Node3D
var _at := Vector2.ZERO  # the tile worked, where the float lands
var _cast: Node3D  # the line out to the water and its float, for gear for the water
var _bite := 0.0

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

## Something is on the line.
func bite() -> void:
	if _cast != null:
		_bite = BITE

## Work at the tile `at` with `tool` (an item key); "" or a tool with nothing to show puts the hands back.
func take(tool: String, at := Vector2.ZERO) -> void:
	_at = at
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
	if held[1] in Tools.WATER:
		if _cast == null:
			_cast = _line()
			skeleton.add_child(_cast)
		_fish()

## The line from the stick (or the hands) to the float, which lies in the rings of the spot and bobs.
func _fish() -> void:
	var tip: Node3D = _prop.find_child("tip", true, false)
	var from: Vector3 = (tip if tip != null else _prop).global_position
	var now := Time.get_ticks_msec() / 1000.0
	var dip := sin(clampf(_bite / BITE, 0.0, 1.0) * PI)
	var float_at := TileSpace.to_world(_at, 0.1 + 0.035 * sin(now * 2.6) - 0.2 * dip)
	var line: Node3D = _cast.get_child(0)
	var along := from - float_at
	line.global_transform = Transform3D(Basis(Quaternion(Vector3.UP, along.normalized())), float_at + along * 0.5)
	line.scale = Vector3(1.0, along.length(), 1.0)
	(_cast.get_child(1) as Node3D).global_position = float_at
	var ring: Node3D = _cast.get_child(2)
	ring.visible = _bite > 0.0
	ring.global_position = TileSpace.to_world(_at, 0.06)
	ring.scale = Vector3.ONE * (1.0 + 2.5 * (1.0 - _bite / BITE))
	_bite = maxf(0.0, _bite - _character.get_process_delta_time())

## A line one metre long, a float and the ring a bite makes, each placed in the world.
func _line() -> Node3D:
	var cast := Node3D.new()
	cast.top_level = true
	var line := Node3D.new()
	cast.add_child(line)
	var thread := BoxMesh.new()
	thread.size = Vector3(0.016, 1.0, 0.016)
	Life._part(line, thread, Vector3.ZERO, Color(0.82, 0.86, 0.86))
	var buoy := Node3D.new()
	cast.add_child(buoy)
	var body := SphereMesh.new()
	body.radius = 0.11
	body.height = 0.2
	body.radial_segments = 8
	body.rings = 4
	Life._part(buoy, body, Vector3.ZERO, Color(0.86, 0.24, 0.12))
	var cap := BoxMesh.new()
	cap.size = Vector3(0.07, 0.1, 0.07)
	Life._part(buoy, cap, Vector3(0.0, 0.11, 0.0), Color(0.92, 0.9, 0.82))
	var ring := TorusMesh.new()
	ring.inner_radius = 0.17
	ring.outer_radius = 0.21
	ring.rings = 16
	ring.ring_segments = 4
	var spread := Node3D.new()
	cast.add_child(spread)
	Life._part(spread, ring, Vector3.ZERO, Color(0.8, 0.88, 0.86))
	spread.visible = false
	return cast

func _put_away() -> void:
	_bite = 0.0
	if _cast != null:
		_cast.queue_free()
		_cast = null
	if _prop != null:
		_prop.queue_free()
		_prop = null
		_character.empty_handed = false
