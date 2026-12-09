## Builds area scenes from code: ground, objects and NPCs as ordinary map nodes (hand-edit them afterwards), and seeded
## scatter of a preset over a rectangle. Coordinates are world tiles (`x` east, `y` north).

const Catalogue := preload("res://addons/map_export/catalogue.gd")
const Nodes := "res://addons/map_export/nodes/%s.gd"

## Presets: `[object key, weight]`, and the share of free tiles that get something.
const PRESETS := {
	"wasteland": {"density": 0.035, "things": [["object.grass_tuft", 40], ["object.dead_tree", 8], ["object.tyre_stack", 3],
		["object.rusty_drum", 3], ["object.oil_drum", 2], ["object.crate", 2], ["object.cable_spool", 1]]},
	"scrapyard": {"density": 0.075, "things": [["object.grass_tuft", 14], ["object.tyre_stack", 6], ["object.rusty_drum", 6],
		["object.oil_drum", 4], ["object.crate", 4], ["object.covered_car", 3], ["object.cargo_stack", 2],
		["object.cable_spool", 2], ["object.slag_heap", 2]]},
	"meadow": {"density": 0.11, "things": [["object.grass_tuft", 70], ["object.broadleaf", 5], ["object.dead_tree", 3],
		["object.pine_small", 4]]},
	"treeline": {"density": 0.34, "things": [["object.pine", 8], ["object.pine_small", 6], ["object.broadleaf", 5],
		["object.dead_tree", 5], ["object.grass_tuft", 10]]},
	"lawn": {"density": 0.04, "things": [["object.grass_tuft", 1]]},
}

var root: Node3D
var rng := RandomNumberGenerator.new()
var _library: RefCounted
var _taken := {}  # Vector3i (x, y, level) -> true, for solid or placed things
var _floor := {}  # Vector3i (x, y, level) -> true, where ground was laid
var _level := 0
var _levels := {}  # level -> its map_level node
var _folders := {}  # name -> Node3D

func _init(area: String, seed_value: int, plane := 0) -> void:
	_library = Catalogue.library()
	rng.seed = seed_value
	root = (load(Nodes % "map_area") as Script).new()
	root.name = area.to_pascal_case()
	root.area = area
	root.plane = plane
	_level = plane

## Everything from now on goes on level `plane` of this area: an upper floor under a `map_level` node.
func on_level(plane: int) -> void:
	_level = plane
	if plane != root.plane and not _levels.has(plane):
		var node: Node3D = (load(Nodes % "map_level") as Script).new()
		node.name = "Level%d" % plane
		node.plane = plane
		node.position.y = plane * 3.0
		root.add_child(node)
		node.owner = root
		_levels[plane] = node

func _folder(name: String) -> Node3D:
	var key := "%d/%s" % [_level, name]
	if not _folders.has(key):
		var folder := Node3D.new()
		folder.name = name
		var parent: Node3D = root if _level == root.plane else _levels[_level]
		parent.add_child(folder, true)
		folder.owner = root
		_folders[key] = folder
	return _folders[key]

func _node(script: String, folder: String, name: String) -> Node3D:
	var node: Node3D = (load(Nodes % script) as Script).new()
	node.name = name
	_folder(folder).add_child(node, true)
	node.owner = root
	return node

## A rectangle of ground, `width` east and `length` north from `(x, y)`. Later calls paint over earlier ones.
func ground(surface: String, x: int, y: int, width: int, length: int) -> void:
	var node := _node("map_ground", "Ground", surface.capitalize())
	node.position = Vector3(x, 0, -y)
	node.surface = surface
	node.size = Vector2i(width, length)
	for tx in range(x, x + width):
		for ty in range(y, y + length):
			if surface != "water":
				_floor[Vector3i(tx, ty, _level)] = true

## Painted ground with its south-west corner at `(x, y)`; set its `rows` (north to south) before saving. Make it
## first, so that rectangles of ground go over it.
func paint(x: int, y: int) -> Node3D:
	var node := _node("map_paint", "Ground", "Paint")
	node.position = Vector3(x, 0, -y)
	return node

## A building's walls round a rectangle: `key` pieces, every third one a `window` if given, leaving out `doors`
## (Vector3i (x, y, side) as in `wall_in`).
func walls(key: String, x: int, y: int, width: int, length: int, doors: Array = [], window := "") -> void:
	var edges := []
	for tx in range(x, x + width):
		edges.append(Vector3i(tx, y + length - 1, 0))
		edges.append(Vector3i(tx, y, 2))
	for ty in range(y, y + length):
		edges.append(Vector3i(x, ty, 1))
		edges.append(Vector3i(x + width - 1, ty, 3))
	for i in edges.size():
		var edge: Vector3i = edges[i]
		if not doors.has(edge):
			_place(window if not window.is_empty() and i % 5 == 2 else key, edge.x, edge.y, edge.z)

## A wall of `key` (a wall-shaped piece) round the edge of everything laid on this level, except where `gaps` (tiles
## given as Vector3i (x, y, side), side 0 north, 1 west, 2 south, 3 east) leaves a doorway.
func wall_in(key: String, gaps: Array = []) -> void:
	var sides := [Vector2i(0, 1), Vector2i(-1, 0), Vector2i(0, -1), Vector2i(1, 0)]
	var tiles: Array = _floor.keys().filter(func(t: Vector3i) -> bool: return t.z == _level)
	tiles.sort()
	for tile: Vector3i in tiles:
		for side in 4:
			var next := tile + Vector3i(sides[side].x, sides[side].y, 0)
			if not _floor.has(next) and not gaps.has(Vector3i(tile.x, tile.y, side)):
				_place(key, tile.x, tile.y, side)

## Keep these tiles clear of scatter.
func reserve(x: int, y: int, width: int, length: int) -> void:
	for tx in range(x, x + width):
		for ty in range(y, y + length):
			_taken[Vector3i(tx, ty, _level)] = true

func tiles_of(key: String, x: int, y: int, rot: int) -> Array:
	var def: Dictionary = _library.object(key)
	var tiles := []
	for dx in int(def.get("width", 1)):
		for dy in int(def.get("length", 1)):
			var turned := Vector2i(dx, dy)
			match rot % 4:
				1: turned = Vector2i(-dy, dx)
				2: turned = Vector2i(-dx, -dy)
				3: turned = Vector2i(dy, -dx)
			tiles.append(Vector2i(x, y) + turned)
	return tiles

## Whether nothing has been placed on tile `(x, y)` of the current level.
func is_free(x: int, y: int) -> bool:
	return not _taken.has(Vector3i(x, y, _level))

## Put an object down whether or not something is there (rails on gravel, a hedge beside a path).
func object(key: String, x: int, y: int, rot := 0) -> void:
	_place(key, x, y, rot)
	for tile: Vector2i in tiles_of(key, x, y, rot):
		_taken[Vector3i(tile.x, tile.y, _level)] = true

## A node and nothing else: walls do not claim their tile.
func _place(key: String, x: int, y: int, rot: int) -> void:
	var node := _node("map_object", "Objects", key.get_slice(".", 1).to_pascal_case())
	node.key = key
	node.position = Vector3(x + 0.5, 0, -(y + 0.5))
	node.rotation.y = rot * PI / 2.0

## `object`, only if every tile it covers is free. Returns whether it was placed.
func try_object(key: String, x: int, y: int, rot := 0) -> bool:
	for tile: Vector2i in tiles_of(key, x, y, rot):
		if _taken.has(Vector3i(tile.x, tile.y, _level)):
			return false
	object(key, x, y, rot)
	return true

func npc(key: String, x: int, y: int, wander := 0) -> void:
	var node := _node("map_npc_spawn", "People", key.get_slice(".", 1).to_pascal_case())
	node.key = key
	node.wander = wander
	node.position = Vector3(x + 0.5, 0, -(y + 0.5))
	_taken[Vector3i(x, y, _level)] = true

## Scatter a preset over a rectangle, leaving reserved and occupied tiles alone. `thin` scales the density.
func scatter(preset: String, x: int, y: int, width: int, length: int, thin := 1.0) -> void:
	var spec: Dictionary = PRESETS[preset]
	var total := 0
	for entry: Array in spec.things:
		total += entry[1]
	for i in int(width * length * spec.density * thin):
		var roll := rng.randi_range(1, total)
		for entry: Array in spec.things:
			roll -= entry[1]
			if roll <= 0:
				var at_x := x + rng.randi_range(0, width - 1)
				var at_y := y + rng.randi_range(0, length - 1)
				var rot := rng.randi_range(0, 3)
				var def: Dictionary = _library.object(entry[0])
				# A wide thing must not reach outside the rectangle, which may be the edge of the ground.
				var inside := true
				for tile: Vector2i in tiles_of(entry[0], at_x, at_y, rot):
					inside = inside and Rect2i(x, y, width, length).has_point(tile)
				if inside:
					try_object(entry[0], at_x, at_y, rot)
				break

## Write the scene. An existing one is left alone unless `force`: after generating, the scene is the source of truth.
func save(path: String, force := false) -> bool:
	if FileAccess.file_exists(path) and not force:
		print("KEPT ", path, " (use --force to overwrite hand edits)")
		return false
	DirAccess.make_dir_recursive_absolute(path.get_base_dir())
	var scene := PackedScene.new()
	scene.pack(root)
	var error := ResourceSaver.save(scene, path)
	print("WROTE ", path, " ", error_string(error))
	return error == OK
