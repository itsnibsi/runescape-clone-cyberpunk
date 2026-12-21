extends Node3D
## What moves and sounds in a district: it reads the district's `life` data and starts one part for each thing the
## data asks for (`traffic.gd`, `rail.gd`, `sky_lanes.gd`, `particles.gd`, `ambient_sound.gd`). Looks and sound only:
## nothing here is game state. Any place can offer any of it; nothing here knows which place it is in.
## The data format is in `docs/design/maps.md` > District data.

const Traffic := preload("res://scripts/district/traffic.gd")
const Rail := preload("res://scripts/district/rail.gd")
const SkyLanes := preload("res://scripts/district/sky_lanes.gd")
const Particles := preload("res://scripts/district/particles.gd")
const AmbientSound := preload("res://scripts/district/ambient_sound.gd")

## `people.call()` is where the people are who are really there (in the district's own metres), so traffic stops for
## them; `hidden_at` says whether the cutaway has lowered a point out of sight.
var people := Callable()
var hidden_at := Callable()
## Where the player is, for what is only heard or seen near them.
var focus := Vector3.ZERO
var camera: Camera3D
var rng := RandomNumberGenerator.new()
## Seconds of life so far; every part keys its bobbing and blinking to it.
var clock := 0.0
var traffic: Traffic

var _build := Callable()
## Parts waiting to start, one a frame, so the district's life does not arrive as one long frame.
var _pending: Array[Callable] = []
var _originals := {}
var _lengths := {}

## `build.call(name)` makes one model of the kit.
func start(data: Dictionary, build: Callable, view: Camera3D) -> void:
	_build = build
	camera = view
	rng.seed = 7
	if data.has("routes") or data.has("posts"):
		traffic = Traffic.new()
		_pending.append(_add.bind(traffic, data))
	if data.has("loops"):
		_pending.append(_add.bind(Rail.new(), data))
	if data.has("sky"):
		_pending.append(_add.bind(SkyLanes.new(), data))
	if data.has("steam") or data.get("rain", false):
		_pending.append(_add.bind(Particles.new(), data))
	if data.has("sounds"):
		_pending.append(_add.bind(AmbientSound.new(), data))

func _add(part: Node, data: Dictionary) -> void:
	part.set("life", self)
	add_child(part)
	part.call("start", data)

func _exit_tree() -> void:
	for node: Node3D in _originals.values():
		node.free()
	_originals.clear()

func _process(delta: float) -> void:
	clock += minf(delta, 0.1)
	if not _pending.is_empty():
		_pending.pop_front().call()

## One model of the kit, not yet in the tree. Each is built once; what moves are copies that share its meshes.
func original(model: String) -> Node3D:
	if not _originals.has(model):
		var built: Node3D = _build.call(model)
		_originals[model] = built if built != null else Node3D.new()
	return _originals[model]

## A copy of a model, in the tree and throwing no shadow: a crowd's shadows cost more than they show at night.
func spawn(model: String) -> Node3D:
	var node: Node3D = original(model).duplicate()
	add_child(node)
	for mesh: GeometryInstance3D in node.find_children("*", "GeometryInstance3D", true, false):
		mesh.cast_shadow = GeometryInstance3D.SHADOW_CASTING_SETTING_OFF
	return node

## How long a model is along its longest side on the ground, in metres.
func length_of(model: String) -> float:
	if not _lengths.has(model):
		var box := AABB()
		var first := true
		for mesh: MeshInstance3D in original(model).find_children("*", "MeshInstance3D", true, false):
			if mesh.mesh == null:
				continue
			var part := mesh.transform * mesh.get_aabb()
			box = part if first else box.merge(part)
			first = false
		_lengths[model] = maxf(box.size.x, box.size.z) if not first else 4.8
	return _lengths[model]

func hidden(point: Vector3) -> bool:
	return hidden_at.is_valid() and hidden_at.call(point)
