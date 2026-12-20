extends Node3D
## The City district, drawn: the buildings, lights, traffic, trains, crowd and rain of `models/city/district.json`
## (made by `tools/world/megacity.py`), over the map squares that say what blocks and what can be looked at. It is
## built a few models a frame as the player comes near and freed when they leave. Looks only.

const Life := preload("res://scripts/city_life.gd")
const WholeCutaway := preload("res://scripts/whole_cutaway.gd")

const DATA := "res://models/city/district.json"
const KIT := "res://models/city/"
## The kit's models that move; loaded with the rest, so their first appearance costs nothing.
const MOVERS := ["car_hatch", "car_sedan", "car_sport", "car_old", "car_green", "van", "van_food", "taxi", "truck",
	"truck_b", "bus", "trike", "av", "av_police", "train"]
## Tiles from the district at which it is built, and at which it is freed again.
const BUILD_WITHIN := 90
const FREE_BEYOND := 130
## Tiles from the district at which the sky turns to the City's.
const NIGHT_WITHIN := 24
## Items put in the tree a frame.
const PER_FRAME := 6
## The crowd drawn only for looks keeps this far from the player: nearer, the people are real ones.
const KEEP_CLEAR := 16.0

var _data := {}
var _built: Node3D  # everything, while the player is near
var _items: Node3D
var _life: Life
var _cut: WholeCutaway
var _scenes := {}  # model path -> PackedScene
var _wanted: Array[String] = []  # paths still loading
var _next := 0
var _people: Array = []

func _init() -> void:
	var parsed: Variant = JSON.parse_string(FileAccess.get_file_as_string(DATA))
	if parsed is Dictionary:
		_data = parsed
		position = Vector3(_data.west, 0.0, -float(_data.north))

## How far `tile` is outside the district, in tiles.
func _away(tile: Vector2i) -> int:
	if _data.is_empty():
		return 1 << 20
	var west := int(_data.west)
	var north := int(_data.north)
	var dx := maxi(maxi(west - tile.x, tile.x - (west + int(_data.size[0]))), 0)
	var dy := maxi(maxi(north - int(_data.size[1]) - tile.y, tile.y - north), 0)
	return maxi(dx, dy)

## Whether someone on `tile` is under the City's sky.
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
		return
	if _built == null:
		if away > BUILD_WITHIN or plane < 0 or not _load():
			return
		_built = Node3D.new()
		add_child(_built)
		_items = Node3D.new()
		_built.add_child(_items)
		_cut = WholeCutaway.new()
		_next = 0
		for lamp: Array in _data.lights:
			_add_light(lamp)
	if _next < _data.items.size():
		_add_items()
		return
	if _life == null:
		_life = Life.new()
		_built.add_child(_life)
		_life.people = func() -> Array: return _people
		_life.hidden_at = func(point: Vector3) -> bool: return _cut.lowered_at(point + position)
		_life.keep_clear = KEEP_CLEAR
		_life.start(_data.life, _spawn, _items, camera)
	_people = people.map(func(at: Vector3) -> Vector3: return at - position)
	if not _people.is_empty():
		_life.focus = _people[0]
		_cut.lower(delta, camera.global_position, people[0] + Vector3.UP * 1.2, true)

## Ask for every model on a loading thread; true once all are in.
func _load() -> bool:
	if _data.is_empty():
		return false
	if _scenes.is_empty() and _wanted.is_empty():
		var paths := {}
		for item: Dictionary in _data.items:
			paths[str(item.model)] = true
		for mover: String in MOVERS:
			paths["city/%s.glb" % mover] = true
		for model: String in paths:
			var path := "res://models/" + model
			if ResourceLoader.load_threaded_request(path) == OK:
				_wanted.append(path)
			else:
				push_warning("missing City model %s" % model)
	for i in range(_wanted.size() - 1, -1, -1):
		var path := _wanted[i]
		match ResourceLoader.load_threaded_get_status(path):
			ResourceLoader.THREAD_LOAD_IN_PROGRESS:
				continue
			ResourceLoader.THREAD_LOAD_LOADED:
				_scenes[path] = ResourceLoader.load_threaded_get(path)
			_:
				push_warning("City model %s does not load" % path)
		_wanted.remove_at(i)
	return _wanted.is_empty()

## One model of the kit, not yet in the tree; an empty node if it is missing.
func _make(path: String) -> Node3D:
	var scene := _scenes.get(path) as PackedScene
	return scene.instantiate() as Node3D if scene != null else Node3D.new()

func _spawn(model: String) -> Node3D:
	return _make("res://models/city/%s.glb" % model)

func _add_items() -> void:
	var walkable := Rect2(position.x, position.z, _data.size[0], _data.size[1]).grow(WholeCutaway.NEAR)
	for i in range(_next, mini(_next + PER_FRAME, _data.items.size())):
		var item: Dictionary = _data.items[i]
		var holder := Node3D.new()
		holder.position = Vector3(item.at[0], item.get("up", 0.0), item.at[1])
		holder.rotation_degrees.y = item.get("turn", 0.0)
		var model := _make("res://models/" + str(item.model))
		holder.add_child(model)
		_items.add_child(holder)
		# What stands far off casts no shadow anyone could see.
		if not walkable.has_point(Vector2(holder.global_position.x, holder.global_position.z)):
			for mesh: GeometryInstance3D in holder.find_children("*", "GeometryInstance3D", true, false):
				mesh.cast_shadow = GeometryInstance3D.SHADOW_CASTING_SETTING_OFF
		_cut.dress(holder, walkable)
	_next += PER_FRAME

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
