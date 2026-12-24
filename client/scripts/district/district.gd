extends Node3D
## A district, drawn: the buildings, lights, traffic, trains and sounds of a data file (format: `docs/design/maps.md` >
## District data), over the map squares that say what blocks and what can be looked at. It is built a few models a
## frame as the player comes near and freed when they leave. Looks and sound only. Any place can have one.

const Life := preload("res://scripts/district/life.gd")
const WholeCutaway := preload("res://scripts/whole_cutaway.gd")

## Tiles from the district at which it is built, and at which it is freed again.
const BUILD_WITHIN := 90
const FREE_BEYOND := 130
## Tiles from the district at which the sky turns to its night.
const NIGHT_WITHIN := 24
## Frames to settle before the first model is asked for, and how many loads may be in flight at once: asking for
## everything in the first frames of a teleport stalled the game for good under load.
const SETTLE_FRAMES := 90
const LOADS_AT_ONCE := 4
## Items put in the tree a frame.
const PER_FRAME := 6
## Far scenery is drawn in batches this wide: one call for every copy of a mesh in a cell, and a cell behind the
## camera still costs nothing.
const BATCH_CELL := 96.0
## Small things (stalls, bins, wrecks) stop being drawn beyond this.
const SMALL_HIGH := 3.5
const SMALL_SEEN := 90.0

var _data := {}
var _built: Node3D  # everything, while the player is near
var _items: Node3D
var _life: Life
var _cut: WholeCutaway
var _scenes := {}  # model path -> PackedScene
var _wanted: Array[String] = []  # paths in flight
var _queued: Array[String] = []  # paths not yet asked for
var _settled := 0
var _next := 0
var _people: Array = []
var _far := {}  # [mesh, cell] -> the transforms of its copies
var _kits := {}  # model path -> one instance whose named nodes are handed out
## What the district is doing, for the hitch log: away, loading, items, life, running.
var stage := "away"

func _init(data_path: String) -> void:
	var parsed: Variant = JSON.parse_string(FileAccess.get_file_as_string(data_path))
	if parsed is Dictionary:
		_data = parsed
		position = Vector3(_data.origin[0], 0.0, -float(_data.origin[1]))

## How far `tile` is outside the district, in tiles.
func _away(tile: Vector2i) -> int:
	if _data.is_empty():
		return 1 << 20
	var west := int(_data.west)
	var north := int(_data.north)
	var dx := maxi(maxi(west - tile.x, tile.x - (west + int(_data.size[0]))), 0)
	var dy := maxi(maxi(north - int(_data.size[1]) - tile.y, tile.y - north), 0)
	return maxi(dx, dy)

## Whether someone on `tile` is under the district's night sky.
func near(tile: Vector2i) -> bool:
	return _away(tile) <= NIGHT_WITHIN

## Call every frame. `people` are where everyone in sight stands, the player's own first.
func update(tile: Vector2i, plane: int, camera: Camera3D, people: Array, delta: float) -> void:
	var away := _away(tile)
	if _built != null and (away > FREE_BEYOND or plane < 0):
		_built.queue_free()
		_built = null
		_life = null
		_cut = null
		stage = "away"
		return
	if _built == null:
		if away > BUILD_WITHIN or plane < 0:
			return
		stage = "loading"
		if not _load():
			return
		_built = Node3D.new()
		add_child(_built)
		_items = Node3D.new()
		_built.add_child(_items)
		_cut = WholeCutaway.new()
		_next = 0
		_far.clear()
		_drop_kits()
		for lamp: Array in _data.lights:
			_add_light(lamp)
	if _next < _data.items.size():
		stage = "items %d/%d" % [_next, _data.items.size()]
		_add_items()
		if _next >= _data.items.size():
			_add_batches()
		return
	if _life == null:
		stage = "life"
		_life = Life.new()
		_built.add_child(_life)
		_life.people = func() -> Array: return _people
		_life.hidden_at = func(point: Vector3) -> bool: return _cut != null and _cut.lowered_at(point + position)
		_life.start(_data.life.merged({"sounds": _data.get("sounds", []), "sound_dir": _data.get("sound_dir", "")}), _spawn, camera)
		_drop_kits()
	stage = "running"
	_people = people.map(func(at: Vector3) -> Vector3: return at - position)
	if not _people.is_empty():
		_life.focus = _people[0]
		_cut.lower(delta, camera.global_position, people[0] + Vector3.UP * 1.2, true)

## Ask for the models on a loading thread, a few at a time; true once all are in.
func _load() -> bool:
	if _data.is_empty():
		return false
	if _scenes.is_empty() and _wanted.is_empty() and _queued.is_empty():
		var paths := {}
		for item: Dictionary in _data.items:
			paths[str(item.model)] = true
		for mover: String in _data.get("preload", []):
			paths["%s/%s.glb" % [_data.vehicles, mover]] = true
		for model: String in paths:
			_queued.append("res://models/" + model)
	_settled += 1
	if _settled < SETTLE_FRAMES:
		return false
	while not _queued.is_empty() and _wanted.size() < LOADS_AT_ONCE:
		var asked: String = _queued.pop_back()
		if ResourceLoader.load_threaded_request(asked) == OK:
			_wanted.append(asked)
		else:
			push_warning("missing district model %s" % asked)
	for i in range(_wanted.size() - 1, -1, -1):
		var path := _wanted[i]
		match ResourceLoader.load_threaded_get_status(path):
			ResourceLoader.THREAD_LOAD_IN_PROGRESS:
				continue
			ResourceLoader.THREAD_LOAD_LOADED:
				_scenes[path] = ResourceLoader.load_threaded_get(path)
			_:
				push_warning("district model %s does not load" % path)
		_wanted.remove_at(i)
	return _wanted.is_empty() and _queued.is_empty()

## One model of the kit, not yet in the tree; an empty node if it is missing.
func _make(path: String) -> Node3D:
	var scene := _scenes.get(path) as PackedScene
	return scene.instantiate() as Node3D if scene != null else Node3D.new()

func _spawn(model: String) -> Node3D:
	return _make("res://models/%s/%s.glb" % [_data.vehicles, model])

## One named node of a kit that holds many buildings, so their textures are in memory once.
func _part(item: Dictionary) -> Node3D:
	var path := "res://models/" + str(item.model)
	if not _kits.has(path):
		_kits[path] = _make(path)
	var found := (_kits[path] as Node3D).find_child(str(item.node), true, false) as Node3D
	if found == null:
		push_warning("district kit has no %s" % item.node)
		return Node3D.new()
	found.get_parent().remove_child(found)
	found.owner = null
	return found

func _drop_kits() -> void:
	for kit: Node3D in _kits.values():
		kit.free()
	_kits.clear()

func _add_items() -> void:
	var walkable := Rect2(_data.west, -float(_data.north), _data.size[0], _data.size[1]).grow(WholeCutaway.NEAR)
	for i in range(_next, mini(_next + PER_FRAME, _data.items.size())):
		var item: Dictionary = _data.items[i]
		var holder := Node3D.new()
		holder.position = Vector3(item.at[0], item.get("up", 0.0), item.at[1])
		holder.rotation_degrees.y = item.get("turn", 0.0)
		var model := _part(item) if item.has("node") else _make("res://models/" + str(item.model))
		holder.add_child(model)
		_items.add_child(holder)
		var meshes := holder.find_children("*", "MeshInstance3D", true, false)
		var whole := item.has("node")  # the kit's nodes all sit at the origin; `dress` sorts out which can be in the way
		if not whole and not walkable.has_point(Vector2(holder.global_position.x, holder.global_position.z)):
			# The holder stays, empty: what moves is found by its place among the items.
			_batch(holder, meshes)
			model.free()
			continue
		# Only a single building can be sunk out of the way; a row that spans streets is opened round the player instead.
		var node := str(item.get("node", ""))
		if not whole or node.begins_with("b_") or node.begins_with("wall_") or node.begins_with("deck_"):
			_cut.dress(holder, walkable)
		elif node.begins_with("shops_") or node.begins_with("shacks_"):
			_cut.dress_holed(holder)
		for mesh: MeshInstance3D in meshes:
			if mesh.mesh != null and (mesh.global_transform * mesh.get_aabb()).end.y < SMALL_HIGH \
					and mesh.get_aabb().get_longest_axis_size() < 12.0:
				mesh.visibility_range_end = SMALL_SEEN
	_next += PER_FRAME

func _batch(holder: Node3D, meshes: Array) -> void:
	var cell := Vector2i((Vector2(holder.position.x, holder.position.z) / BATCH_CELL).floor())
	for mesh: MeshInstance3D in meshes:
		var key := [mesh.mesh, cell]
		if not _far.has(key):
			_far[key] = []
		_far[key].append(global_transform.affine_inverse() * mesh.global_transform)

## What stands far off: no shadow anyone could see, never in the way, so copies share a draw call.
func _add_batches() -> void:
	for key: Array in _far:
		var many := MultiMesh.new()
		many.transform_format = MultiMesh.TRANSFORM_3D
		many.mesh = key[0]
		many.instance_count = _far[key].size()
		for i in many.instance_count:
			many.set_instance_transform(i, _far[key][i])
		var node := MultiMeshInstance3D.new()
		node.multimesh = many
		node.cast_shadow = GeometryInstance3D.SHADOW_CASTING_SETTING_OFF
		_built.add_child(node)
	_far.clear()

func _add_light(lamp: Array) -> void:
	var light := OmniLight3D.new()
	light.position = Vector3(lamp[0], lamp[1], lamp[2])
	light.light_color = Color.html(lamp[3])
	light.light_energy = lamp[4]
	light.omni_range = lamp[5]
	light.omni_attenuation = 1.4
	light.distance_fade_enabled = true
	light.distance_fade_begin = 45.0
	light.distance_fade_length = 15.0
	_built.add_child(light)
