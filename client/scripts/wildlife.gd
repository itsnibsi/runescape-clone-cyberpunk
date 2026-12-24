extends Node3D
## The small lives of the world: birds that burst up when walked at, beasts that bolt or stand and watch, rats along
## walls, a heron, fish, moths, fireflies and bats. Looks only: nothing here can be clicked, blocks a
## tile or is known to the server. Which animal lives where is `client/wildlife/wildlife.json`, read against the map
## (ground, what stands there, water, collision) and seeded by place, so a place keeps its own. The models are
## `tools/blender/neon/fauna.py`. See `docs/design/maps.md` > Wildlife.

const TileSpace := preload("res://scripts/tile_space.gd")
const AreaLook := preload("res://scripts/area_look.gd")
const Models := preload("res://scripts/models.gd")
const Accessibility := preload("res://scripts/ui/accessibility.gd")
const CREATURE := preload("res://wildlife/creature.gdshader")
const GLINT := preload("res://wildlife/glint.gdshader")
const RING := preload("res://wildlife/ring.gdshader")
const DATA := "res://wildlife/wildlife.json"

## Tiles along a cell: the piece of the world that is peopled, or emptied, at one go.
const CELL := 16
## Cells this close (metres, to their middle) are given their animals; this far, they lose them again. What is past
## `FADE` from the player is not drawn, so neither is ever seen to happen.
const NEAR := 52.0
const FAR := 76.0
const FADE := Vector2(34.0, 40.0)
const AWAKE := 41.0
const SQUARE := 64
const BLOCKED := 1
const WATER := 1 << 10
const OBJECTS_A_FRAME := 250
const IS_REEDS := 1
const IS_COVER := 2
const IS_TREE := 4
const IS_LAMP := 8
const IS_PERCH := 16
const IS_FOOD := 32
const IS_STRUNG := 64

enum { IDLE, STARTLE, AIR, LAND, LOOK, MOVE, FLEE }

## What a map object is to an animal, by the start of its key after `object.`.
const TREES := ["pine", "broadleaf", "birch", "dead_tree", "dead_b", "tree_"]
const COVER := ["grass_", "bush", "fern", "weeds", "bramble", "wheat", "stubble", "furrow", "crop_", "flowers", "hay_"]
const LAMPS := ["street_lamp", "lamp_low", "lamp_double", "yard_lamp", "city_lamp", "footing_lamp_lit", "lamp_work"]
const PERCHES := ["shed_wall", "house_wall", "rock_wall", "hedge", "chain_fence", "footing_fence", "wire_fence",
	"footing_post", "power_pole", "container_", "cargo_stack", "grey_cargo", "crate", "rusty_drum", "street_lamp",
	"lamp_low", "bench", "hay_bales", "line_barrier", "road_barrier", "stump", "fallen_log", "battery_wall", "scrap_wall"]
## Where there are crumbs: pigeons settle by these.
const FOOD := ["bench", "city_bench", "table_", "stall_", "noodle", "city_food_stall", "market_", "food_crates",
	"city_bin", "dumpster", "trash_bags", "acres_bin"]
## Anything that stands this far above its foot is something to fly over or round; past `TOO_HIGH`, round.
## Strung overhead: the box is mostly air, so it is no roof.
const STRUNG := ["lanterns", "cables", "dead_cable", "laundry_line", "footing_lantern_line"]
const ROOF_FROM := 1.3
const TOO_HIGH := 7.0

## How each model is jointed (metres): wing root out and up, hips (and whether the legs tuck in flight), neck.
const BODIES := {
	"crow": {"shoulder": 0.08, "shoulder_y": 0.24, "hip": Vector2(0.123, 1), "neck": Vector2(0.24, 0.11)},
	"pigeon": {"shoulder": 0.076, "shoulder_y": 0.226, "hip": Vector2(0.115, 1), "neck": Vector2(0.23, 0.105)},
	"gull": {"shoulder": 0.09, "shoulder_y": 0.27, "hip": Vector2(0.14, 1), "neck": Vector2(0.27, 0.12)},
	"heron": {"shoulder": 0.1, "shoulder_y": 0.82, "hip": Vector2(0.66, 1), "neck": Vector2(0.8, 0.15)},
	"rabbit": {"hip": Vector2(0.14, 0), "neck": Vector2(0.26, 0.09)},
	"fox": {"hip": Vector2(0.38, 0), "neck": Vector2(0.45, 0.2)},
	"deer": {"hip": Vector2(0.8, 0), "neck": Vector2(0.92, 0.38)},
	"rat": {"hip": Vector2(0.07, 0), "neck": Vector2(0.09, 0.13)},
	"fish": {},
	"bat": {"shoulder": 0.03, "shoulder_y": 0.01},
}

class Animal:
	var kind: String
	var spec: Dictionary
	var group: Group
	var pos := Vector3.ZERO
	var vel := Vector3.ZERO
	var spot := Vector3.ZERO  # where it stands, or means to
	var home := Vector3.ZERO
	var state := 0
	var act := 0
	var t := 0.0  # seconds in this state
	var until := 1.0
	var yaw := 0.0
	var face := 0.0
	var pitch := 0.0
	var roll := 0.0
	var phase := 0.0
	var amp := 0.0
	var fold := 1.0
	var dip := 0.0
	var seed := 0.0
	var gone := 0.0  # metres run, for the step
	var owed := 0.0  # seconds not yet lived
	var turn := 0  # which frame of four it is thought about on, when calm
	var many: MultiMesh  # what it is drawn with
	var size := 1.0
	var bird := false
	var drawn_as := Transform3D.IDENTITY  # as last thought about

class Group:
	var cell: Vector2i
	var roost := Vector3.ZERO
	var turn := 1.0
	var animals: Array[Animal] = []

class Cell:
	var trees: Array[Vector3] = []  # crowns
	var lamps: Array[Vector3] = []  # heads
	var perches: Array[Vector3] = []
	var cover: Array[Vector2i] = []
	var reeds: Array[Vector2i] = []
	var group_list: Array[Group] = []
	var glow: Array[Vector3] = []  # where fireflies hang
	var food: Array[Vector2i] = []
	var peopled := false

var world: Node3D
## Average time a frame of this costs, microseconds (`--wildlife-stats` prints it).
var cost_usec := 0.0

var _data := {}
var _map: Node3D
var _library: RefCounted
var _cells := {}  # Vector2i -> Cell
var _rows := {}  # map square -> its ground rows, [] where there is none
var _roofs := {}  # map square -> the height of what stands on each of its tiles
## Frames a bird on the wing spent inside something (`--wildlife-stats` prints it; it should stay 0).
var _clips := 0
var _indexing: Variant = null  # {square, objects, next}
var _classes := {}  # map object key -> its class bits
var _tops := {}  # object key -> the model's box, or null
var _rng := RandomNumberGenerator.new()
var _swarm := {}  # species -> MultiMesh
var _drawn := {}  # species -> instances this frame
var _materials: Array[ShaderMaterial] = []
var _moths: MultiMesh
var _flies: MultiMesh
var _bats: MultiMesh
var _rings: MultiMesh
var _fish: MultiMesh
var _ring_next := 0
var _jumps: Array[Dictionary] = []
var _until_fish := 1.0
var _until_glints := 0.0
var _clock := 0.0
var _last := Vector3(1e9, 0, 0)
var _peopled_at := Vector2(1e9, 0)
var _wanting := true  # cells near by still wait for their animals
var _frame := 0
var _parts := [0, 0, 0, 0]  # microseconds: peopling, living, water, lights
var _worst := 0
var _level := -1
var _stats := false
var _stat_frames := 0
var _stat_usec := 0

func _init(owner_world: Node3D) -> void:
	world = owner_world
	name = "Wildlife"
	visible = false

func _ready() -> void:
	var parsed: Variant = JSON.parse_string(FileAccess.get_file_as_string(DATA))
	if parsed is Dictionary:
		_data = parsed
	_stats = "--wildlife-stats" in OS.get_cmdline_user_args()
	for kind: String in _data.get("species", {}):
		var spec: Dictionary = _data.species[kind]
		_swarm[kind] = _many(_mesh(spec.model), _creature(spec.model, 0), 64)
	_moths = _many(_quad(), _glint(0, Color(0.76, 0.72, 0.63, 0.95), 1.0, 0.085, Vector2(18, 24)), 64)
	_flies = _many(_quad(), _glint(1, Color(0.8, 0.94, 0.46, 0.85), 1.5, 0.12, Vector2(24, 31)), 200)
	_rings = _many(_quad(), _ring_look(), 12)
	var roosts: Array = _data.get("bats", [])
	var count := 0
	for roost: Dictionary in roosts:
		count += int(roost.count)
	if _data.get("fish", false):
		_fish = _many(_mesh("fish"), _creature("fish", 0), 4)
	if count > 0:
		var bat := _creature("bat", 1)
		bat.set_shader_parameter("fade", Vector2(55, 70))
		bat.set_shader_parameter("lift", 0.0)
		_bats = _many(_mesh("bat"), bat, count)
	_rng.seed = 11

# ---- what is drawn with ----

func _many(mesh: Mesh, material: Material, capacity: int) -> MultiMesh:
	var many := MultiMesh.new()
	many.transform_format = MultiMesh.TRANSFORM_3D
	many.use_custom_data = true
	many.mesh = mesh
	many.instance_count = capacity
	many.visible_instance_count = 0
	var node := MultiMeshInstance3D.new()
	node.multimesh = many
	node.material_override = material
	node.cast_shadow = GeometryInstance3D.SHADOW_CASTING_SETTING_OFF
	# Instances move and shaders move them further: never culled as one box.
	node.custom_aabb = AABB(Vector3(-4000, -50, -4000), Vector3(8000, 200, 8000))
	add_child(node)
	return many

func _mesh(model: String) -> Mesh:
	var scene: PackedScene = load("res://models/neon/fauna/%s.glb" % model)
	var made := scene.instantiate()
	var found := made.find_children("*", "MeshInstance3D", true, false)
	var mesh: Mesh = (found[0] as MeshInstance3D).mesh if not found.is_empty() else (made as MeshInstance3D).mesh
	made.free()
	return mesh

func _creature(model: String, motion: int) -> ShaderMaterial:
	var material := ShaderMaterial.new()
	material.shader = CREATURE
	material.set_shader_parameter("motion", motion)
	material.set_shader_parameter("fade", FADE)
	material.set_shader_parameter("lift", 0.14 if model == "crow" or model == "rat" else 0.09)
	for part: String in BODIES[model]:
		material.set_shader_parameter(part, BODIES[model][part])
	_materials.append(material)
	return material

func _glint(motion: int, colour: Color, glow: float, size: float, fade: Vector2) -> ShaderMaterial:
	var material := ShaderMaterial.new()
	material.shader = GLINT
	material.set_shader_parameter("motion", motion)
	material.set_shader_parameter("colour", colour)
	material.set_shader_parameter("glow", glow)
	material.set_shader_parameter("size", size)
	material.set_shader_parameter("fade", fade)
	_materials.append(material)
	return material

func _ring_look() -> ShaderMaterial:
	var material := ShaderMaterial.new()
	material.shader = RING
	material.set_shader_parameter("fade", Vector2(30, 38))
	_materials.append(material)
	return material

func _quad() -> Mesh:
	var quad := QuadMesh.new()
	quad.size = Vector2(2, 2)
	return quad

# ---- each frame ----

func _process(delta: float) -> void:
	var own: int = world.conn.own_id()
	var there: bool = world.views.has(own) and world.map != null and world.map.library != null and world.plane == 0 \
			and not world._studio and not world.editing_map()
	var level: int = world.quality.values.get("life", 2) if world.quality != null else 2
	visible = there and level > 0
	if not visible:
		return
	var began := Time.get_ticks_usec()
	delta = minf(delta, 0.1)
	_clock += delta
	var player: Vector3 = world.views[own].position
	if world.map != _map or level != _level:
		_forget()
		_map = world.map
		_library = _map.library
		_level = level
	var jumped := player.distance_to(_last) > 12.0
	_last = player
	var t0 := Time.get_ticks_usec()
	_populate(player, jumped)
	var t1 := Time.get_ticks_usec()
	_live(delta, player)
	var t2 := Time.get_ticks_usec()
	if _fish != null:
		_water(delta, player)
	var t3 := Time.get_ticks_usec()
	_until_glints -= delta
	if _until_glints <= 0.0 or jumped:
		_until_glints = 0.5
		_glints(player)
	if _stats and not jumped:
		_parts[0] += t1 - t0
		_parts[1] += t2 - t1
		_parts[2] += t3 - t2
		_parts[3] += Time.get_ticks_usec() - t3
		_worst = maxi(_worst, Time.get_ticks_usec() - t0)
	for material in _materials:
		material.set_shader_parameter("player", player)
	(_materials_of(_rings)).set_shader_parameter("clock", _clock)
	_materials_of(_flies).set_shader_parameter("steady", 1.0 if Accessibility.reduced_flicker else 0.0)
	var used := Time.get_ticks_usec() - began
	cost_usec = lerpf(cost_usec, used, 0.02)
	if _stats:
		_stat_frames += 1
		_stat_usec += used
		if _stat_frames == 300:
			var animals := 0
			for kind: String in _swarm:
				animals += _swarm[kind].visible_instance_count
			print("WILDLIFE %.0f us a frame (people %d, live %d, water %d, lights %d; worst %d), %d animals, %d moths, %d fireflies, %d fly-throughs" % [
					_stat_usec / 300.0, _parts[0] / 300, _parts[1] / 300, _parts[2] / 300, _parts[3] / 300, _worst,
					animals, _moths.visible_instance_count, _flies.visible_instance_count, _clips])
			for kind: String in _swarm:
				for cell: Cell in _cells.values():
					for group in cell.group_list:
						if group.animals[0].kind == kind and group.animals[0].pos.distance_to(player) < 30.0:
							print("WILDLIFE at %s %.0f,%.0f (%d)" % [kind, group.animals[0].pos.x, -group.animals[0].pos.z, group.animals.size()])
			_parts = [0, 0, 0, 0]
			_worst = 0
			_stat_frames = 0
			_stat_usec = 0

func _materials_of(many: MultiMesh) -> ShaderMaterial:
	for node: Node in get_children():
		if node is MultiMeshInstance3D and node.multimesh == many:
			return node.material_override
	return null

## How many animals are about, how many are on the wing, and how many moths and fireflies (the world smoke asks).
func population(state := -1) -> int:
	var count := 0
	for cell: Cell in _cells.values():
		for group in cell.group_list:
			for a in group.animals:
				if state < 0 or a.state == state:
					count += 1
	return count

func flying() -> int:
	return population(AIR)

func lights() -> int:
	return _moths.visible_instance_count + _flies.visible_instance_count

func _forget() -> void:
	_cells.clear()
	_rows.clear()
	_roofs.clear()
	_indexing = null
	_jumps.clear()
	_last = Vector3(1e9, 0, 0)
	_wanting = true

# ---- reading the map ----

## The ground letter at `tile`, "" where there is no map.
func _letter(tile: Vector2i) -> String:
	var square := Vector2i(floori(tile.x / float(SQUARE)), floori(tile.y / float(SQUARE)))
	var rows: PackedStringArray = _rows.get(square, PackedStringArray())
	if rows.is_empty():
		return ""
	return rows[SQUARE - 1 - posmod(tile.y, SQUARE)][posmod(tile.x, SQUARE)]

func _flags(tile: Vector2i) -> int:
	return _library.collision_flags(tile, 0)

func _free(tile: Vector2i) -> bool:
	return _flags(tile) & (BLOCKED | WATER) == 0

func _wet(tile: Vector2i) -> bool:
	return _flags(tile) & WATER != 0

func _at(tile: Vector2i, jitter := Vector2.ZERO) -> Vector3:
	var x := tile.x + 0.5 + jitter.x
	var z := -(tile.y + 0.5 + jitter.y)
	return Vector3(x, TileSpace.surface(x, z), z)

func _cell(key: Vector2i) -> Cell:
	if not _cells.has(key):
		_cells[key] = Cell.new()
	return _cells[key]

static func _is_a(key: String, kinds: Array) -> bool:
	for kind: String in kinds:
		if key.begins_with(kind):
			return true
	return false

## Read one map square into the cells, a few hundred objects a frame. True once all of it is in.
func _index(square: Vector2i, budget: int) -> bool:
	if _rows.has(square):
		return true
	if _indexing == null:
		var data: Dictionary = _map._square_data(Vector3i(square.x, square.y, 0))
		if data.is_empty():
			_rows[square] = PackedStringArray()
			return true
		_indexing = {"square": square, "data": data, "next": 0}
	if _indexing.square != square:
		square = _indexing.square
	var objects: Array = _indexing.data.objects
	var end := mini(int(_indexing.next) + budget, objects.size())
	for i in range(int(_indexing.next), end):
		var placed: Dictionary = objects[i]
		if placed.has("var"):
			continue  # comes and goes with the story
		var what: int = _classes.get(placed.key, -1)
		if what < 0:
			what = _class_of(placed.key)
		var tile := Vector2i(placed.x, placed.y)
		var key := Vector2i(floori(tile.x / float(CELL)), floori(tile.y / float(CELL)))
		if what & IS_REEDS:
			_cell(key).reeds.append(tile)
		elif what & IS_COVER:
			_cell(key).cover.append(tile)
		if what & IS_FOOD:
			_cell(key).food.append(tile)
		if what & (IS_REEDS | IS_COVER):
			continue
		var box: Variant = _box(placed.key)
		if box == null:
			continue
		var stands: Transform3D = _map.standing(placed, TileSpace.ground(Vector2(tile) + Vector2(0.5, 0.5)))
		var around: AABB = stands * (box as AABB)
		if around.end.y - stands.origin.y > ROOF_FROM and not what & IS_STRUNG:
			_raise(around)
		if not what & (IS_TREE | IS_LAMP | IS_PERCH):
			continue
		var cell := _cell(key)
		var top: Vector3 = stands * Vector3(box.get_center().x, box.end.y, box.get_center().z)
		if what & IS_TREE:
			cell.trees.append(Vector3(top.x, top.y * 0.82, top.z))
		if what & IS_LAMP:
			cell.lamps.append(top - Vector3(0, 0.3, 0))
		if what & IS_PERCH and top.y < 6.0:
			cell.perches.append(top)
	_indexing.next = end
	if end < objects.size():
		return false
	_rows[square] = _indexing.data.rows
	_indexing = null
	return true

## Mark the tiles under `around` as standing that high.
func _raise(around: AABB) -> void:
	var x0 := floori(around.position.x + 0.3)
	var y0 := floori(-around.end.z + 0.3)
	var x1 := maxi(x0, floori(around.end.x - 0.3))
	var y1 := maxi(y0, floori(-around.position.z - 0.3))
	for x in range(x0, mini(x1, x0 + 40) + 1):
		for y in range(y0, mini(y1, y0 + 40) + 1):
			var square := Vector2i(floori(x / float(SQUARE)), floori(y / float(SQUARE)))
			if not _roofs.has(square):
				var flat := []
				flat.resize(SQUARE * SQUARE)
				flat.fill(-100.0)
				_roofs[square] = flat
			var at := posmod(y, SQUARE) * SQUARE + posmod(x, SQUARE)
			_roofs[square][at] = maxf(_roofs[square][at], around.end.y)

## The height of what stands at a point of the world, far below ground where nothing does.
func _roof(at: Vector3) -> float:
	var x := floori(at.x)
	var y := floori(-at.z)
	var grid: Variant = _roofs.get(Vector2i(floori(x / float(SQUARE)), floori(y / float(SQUARE))))
	return -100.0 if grid == null else grid[posmod(y, SQUARE) * SQUARE + posmod(x, SQUARE)]

func _class_of(object: String) -> int:
	var key := object.trim_prefix("object.")
	var what := 0
	if key.begins_with("reeds"):
		what |= IS_REEDS
	elif _is_a(key, COVER):
		what |= IS_COVER
	if _is_a(key, TREES):
		what |= IS_TREE
	if _is_a(key, LAMPS):
		what |= IS_LAMP
	if _is_a(key, PERCHES):
		what |= IS_PERCH
	if _is_a(key, STRUNG):
		what |= IS_STRUNG
	if _is_a(key, FOOD):
		what |= IS_FOOD
	_classes[object] = what
	return what

func _box(key: String) -> Variant:
	if not _tops.has(key):
		var def: Dictionary = _library.object(key)
		var scene: Variant = Models.scene(def.get("model", ""))
		if scene == null:
			_tops[key] = null
		else:
			var model: Node3D = Models.from_scene(scene, def.get("model", ""))
			var box: AABB = _map._extent(model, Transform3D.IDENTITY)
			model.free()
			_tops[key] = box if box.size.y > 0.0 else null
	return _tops[key]

# ---- peopling the cells ----

func _populate(player: Vector3, jumped: bool) -> void:
	var here := Vector2(player.x, -player.z)
	if not jumped and not _wanting and here.distance_to(_peopled_at) < 1.5:
		return
	_peopled_at = here
	_wanting = true
	var centre := Vector2i((here / CELL).floor())
	var reach := ceili(NEAR / CELL)
	var want: Array[Vector2i] = []
	for dx in range(-reach, reach + 1):
		for dy in range(-reach, reach + 1):
			var key := centre + Vector2i(dx, dy)
			if (Vector2(key) * CELL + Vector2.ONE * CELL * 0.5).distance_to(here) < NEAR and not _cell(key).peopled:
				want.append(key)
	if jumped:
		for key: Vector2i in _cells.keys():
			_drop_if_far(key, here)
	if want.is_empty():
		_wanting = false
		return
	want.sort_custom(func(a: Vector2i, b: Vector2i) -> bool:
		return (Vector2(a) * CELL).distance_squared_to(here - Vector2.ONE * CELL * 0.5) \
				< (Vector2(b) * CELL).distance_squared_to(here - Vector2.ONE * CELL * 0.5))
	# Arriving somewhere new, everything at once; walking, a cell a frame.
	var budget := 1 << 20 if jumped else OBJECTS_A_FRAME
	for key in want:
		var square := Vector2i(floori(key.x * CELL / float(SQUARE)), floori(key.y * CELL / float(SQUARE)))
		while not _index(square, budget):
			if not jumped:
				return
		_people(key, player)
		if not jumped:
			break
	for key: Vector2i in _cells.keys():
		_drop_if_far(key, here)

func _drop_if_far(key: Vector2i, here: Vector2) -> void:
	var cell: Cell = _cells[key]
	if cell.peopled and (Vector2(key) * CELL + Vector2.ONE * CELL * 0.5).distance_to(here) > FAR:
		cell.group_list.clear()
		cell.peopled = false

func _town(tile: Vector2i) -> bool:
	for r: Array in _data.get("towns", []):
		if tile.x >= r[0] and tile.y >= r[1] and tile.x <= r[2] and tile.y <= r[3]:
			return true
	return false

func _people(key: Vector2i, player: Vector3) -> void:
	var cell := _cell(key)
	cell.peopled = true
	cell.glow.clear()
	var corner := key * CELL
	var rng := RandomNumberGenerator.new()
	rng.seed = hash("cell %d %d" % [key.x, key.y])
	# A look at the cell through a scatter of its tiles.
	var open: Array[Vector2i] = []
	var water: Array[Vector2i] = []
	for i in 56:
		var tile := corner + Vector2i(rng.randi_range(0, CELL - 1), rng.randi_range(0, CELL - 1))
		if _wet(tile):
			water.append(tile)
		elif _free(tile) and _letter(tile) != "":
			open.append(tile)
	var town := _town(corner + Vector2i.ONE * (CELL / 2))
	for kind: String in _data.species:
		var spec: Dictionary = _data.species[kind]
		var own_rng := RandomNumberGenerator.new()
		own_rng.seed = hash("%s %d %d" % [kind, key.x, key.y])
		for flock: Dictionary in _data.get("flocks", []):
			if flock.species == kind and Vector2i(floori(flock.at[0] / float(CELL)), floori(flock.at[1] / float(CELL))) == key:
				_gather(cell, key, kind, spec, Vector2i(flock.at[0], flock.at[1]), int(flock.count), own_rng)
		var crumbs: bool = spec.get("food", false) and not cell.food.is_empty()
		var chance: float = (spec.chance * (2.0 if crumbs else 1.0)) * (0.55 if _level == 1 else 1.0)
		if own_rng.randf() > chance:
			continue
		var where: String = spec.where
		if where == "town" and not town or where == "wild" and town or not _lives_at(spec, corner.x + CELL / 2):
			continue
		if spec.has("water") and water.size() < int(spec.water):
			continue
		if spec.has("need") and (cell.cover.size() < int(spec.need.get("cover", 0)) or cell.trees.size() < int(spec.need.get("trees", 0))):
			continue
		var places: Array[Vector2i] = []
		for tile in (water if spec.get("shallows", false) else open):
			if spec.get("shallows", false):
				if _shallow(tile):
					places.append(tile)
			elif String(spec.ground).contains(_letter(tile)) and (not spec.get("walls", false) or _by_wall(tile)):
				places.append(tile)
		if places.is_empty():
			continue
		var count := own_rng.randi_range(int(spec.group[0]), int(spec.group[1]))
		if _level == 1:
			count = ceili(count / 2.0)
		var anchor: Vector2i = places[own_rng.randi_range(0, places.size() - 1)]
		if crumbs:
			# By the stall or the bench, on the first side of it that is open.
			var by := cell.food[own_rng.randi_range(0, cell.food.size() - 1)]
			for step: Vector2i in [Vector2i(0, -2), Vector2i(2, 0), Vector2i(-2, 0), Vector2i(0, 2), Vector2i(1, -1), Vector2i(-1, -1)]:
				if _free(by + step):
					anchor = by + step
					break
		_gather(cell, key, kind, spec, anchor, count, own_rng)
	# Fireflies keep to reeds, and to grass under trees, away from any town.
	if not town and _lives_at(_data.get("fireflies", {"areas": []}), corner.x + CELL / 2):
		var spots := cell.reeds.duplicate()
		if cell.trees.size() >= 2 or cell.cover.size() >= 8:
			spots.append_array(cell.cover)
		var most := mini(spots.size(), 3 if not cell.reeds.is_empty() else 2)
		for i in most:
			cell.glow.append(_at(spots[rng.randi_range(0, spots.size() - 1)]))

## Whether a species' `areas` (stretches of x, where given) take in `x`.
func _lives_at(spec: Dictionary, x: int) -> bool:
	if not spec.has("areas"):
		return true
	for stretch: Array in spec.areas:
		if x >= stretch[0] and x <= stretch[1]:
			return true
	return false

## A water tile with land beside it, where something long-legged can stand.
func _shallow(tile: Vector2i) -> bool:
	for step: Vector2i in [Vector2i(1, 0), Vector2i(-1, 0), Vector2i(0, 1), Vector2i(0, -1)]:
		if not _wet(tile + step) and _letter(tile + step) != "":
			return _wet(tile)
	return false

func _by_wall(tile: Vector2i) -> bool:
	for step: Vector2i in [Vector2i(1, 0), Vector2i(-1, 0), Vector2i(0, 1), Vector2i(0, -1)]:
		if _flags(tile + step) & (BLOCKED | WATER) == BLOCKED:
			return true
	return false

func _gather(cell: Cell, key: Vector2i, kind: String, spec: Dictionary, anchor: Vector2i, count: int, rng: RandomNumberGenerator) -> void:
	var group := Group.new()
	group.cell = key
	group.turn = 1.0 if rng.randf() < 0.5 else -1.0
	group.roost = _at(anchor)
	for i in count:
		var spot: Variant = _place(cell, spec, anchor, rng)
		if spot == null:
			continue
		var animal := Animal.new()
		animal.kind = kind
		animal.spec = spec
		animal.group = group
		animal.pos = spot
		animal.spot = spot
		animal.home = spot
		animal.yaw = rng.randf() * TAU
		animal.face = animal.yaw
		animal.seed = rng.randf()
		animal.turn = i
		animal.many = _swarm[kind]
		animal.size = spec.get("scale", 1.0)
		animal.bird = spec.kind == "bird"
		animal.drawn_as = _xf(animal)
		animal.until = rng.randf_range(0.2, 2.5)
		animal.phase = rng.randf() * TAU
		group.animals.append(animal)
	if not group.animals.is_empty():
		cell.group_list.append(group)
## Somewhere for one of a group to be: on something low to perch on, or on the ground near `anchor`.
func _place(cell: Cell, spec: Dictionary, anchor: Vector2i, rng: RandomNumberGenerator) -> Variant:
	if spec.kind == "bird" and rng.randf() < float(spec.perch):
		var near := cell.perches.filter(func(p: Vector3) -> bool: return Vector2(p.x - anchor.x, -p.z - anchor.y).length() < 9.0 and _roof(p) <= p.y + 0.15)
		if not near.is_empty():
			return near[rng.randi_range(0, near.size() - 1)]
	var spread := 3 if spec.kind == "bird" else 4
	for i in 12:
		var tile := anchor + Vector2i(rng.randi_range(-spread, spread), rng.randi_range(-spread, spread))
		if spec.get("shallows", false):
			if _shallow(tile) and _roof(_at(tile)) <= _at(tile).y + 0.2:
				return _at(tile) - Vector3(0, 0.22, 0)
		elif _free(tile) and (not spec.get("walls", false) or _by_wall(tile)):
			var at := _at(tile, Vector2(rng.randf_range(-0.35, 0.35), rng.randf_range(-0.35, 0.35)))
			if spec.kind == "bird" and _roof(at) > at.y + 0.2:
				continue  # under something: it could not get up from there
			return at + _wall_side(tile) if spec.get("walls", false) else at
	return null

## Toward the wall beside `tile`.
func _wall_side(tile: Vector2i) -> Vector3:
	for step: Vector2i in [Vector2i(1, 0), Vector2i(-1, 0), Vector2i(0, 1), Vector2i(0, -1)]:
		if _flags(tile + step) & (BLOCKED | WATER) == BLOCKED:
			return Vector3(step.x, 0, -step.y) * 0.22
	return Vector3.ZERO

# ---- living ----

func _live(delta: float, player: Vector3) -> void:
	_frame += 1
	for kind: String in _swarm:
		_drawn[kind] = 0
	for cell: Cell in _cells.values():
		for group in cell.group_list:
			for a in group.animals:
				var away := Vector2(a.pos.x - player.x, a.pos.z - player.z).length()
				if away > AWAKE and a.state != AIR and a.state != LAND:
					continue
				# What is standing about, out of the way, is not thought about every frame.
				a.owed += delta
				var every := 1
				if a.state == IDLE or a.state == LOOK:
					if away > 9.0:
						every = 4 if a.act < 2 else 2
				elif away > 16.0 and a.state != STARTLE:
					every = 2
				if every == 1 or (_frame + a.turn) % every == 0:
					a.t += a.owed
					if a.bird:
						_bird(a, a.owed, player)
					else:
						_beast(a, a.owed, player)
					a.owed = 0.0
					a.drawn_as = _xf(a)
				var many := a.many
				var i: int = _drawn[a.kind]
				if i >= many.instance_count:
					continue
				many.set_instance_transform(i, a.drawn_as)
				many.set_instance_custom_data(i, Color(a.phase, a.amp, a.fold, a.dip))
				_drawn[a.kind] = i + 1
	for kind: String in _swarm:
		_swarm[kind].visible_instance_count = _drawn[kind]

func _xf(a: Animal) -> Transform3D:
	var basis := Basis.from_euler(Vector3(a.pitch, a.yaw, a.roll), EULER_ORDER_YXZ)
	return Transform3D(basis.scaled_local(Vector3.ONE * a.size), a.pos)

func _to(a: Animal, state: int, until := 1.0) -> void:
	a.state = state
	a.t = 0.0
	a.until = until

# -- birds --

func _bird(a: Animal, delta: float, player: Vector3) -> void:
	var near := Vector2(a.pos.x - player.x, a.pos.z - player.z).length()
	match a.state:
		IDLE:
			if near < float(a.spec.flee):
				_startle(a, player)
			_idle_bird(a, delta)
		STARTLE:
			a.dip = lerpf(a.dip, -0.4, delta * 12.0)  # head up
			if a.t >= a.until:
				_take_off(a, player)
		AIR:
			_fly(a, delta, player)
		LAND:
			_land(a, delta, player)

## One sees you; the rest go within half a second of it.
func _startle(a: Animal, player: Vector3) -> void:
	_to(a, STARTLE, _rng.randf_range(0.0, 0.12))
	for other in a.group.animals:
		if other != a and other.state == IDLE and other.pos.distance_to(a.pos) < 9.0:
			_to(other, STARTLE, _rng.randf_range(0.06, 0.45))
	# Where they mean to make for: the far side of where they were from you, and open sky if there is any that way.
	var from := a.pos - player
	from.y = 0.0
	var far := _rng.randf_range(8.0, 13.0)
	var swing := _rng.randf_range(-0.7, 0.7)
	for turn: float in [0.0, 0.8, -0.8, 1.6, -1.6, 2.4, -2.4]:
		var off := from.normalized().rotated(Vector3.UP, swing + turn) * far
		a.group.roost = Vector3(a.pos.x + off.x, a.pos.y, a.pos.z + off.z)
		if _roof(a.group.roost) < a.pos.y + 0.5:
			break

func _take_off(a: Animal, player: Vector3) -> void:
	var from := a.pos - player
	from.y = 0.0
	from = from.normalized().rotated(Vector3.UP, _rng.randf_range(-0.9, 0.9))
	var speed: float = a.spec.speed
	a.vel = from * speed * _rng.randf_range(0.35, 0.6) + Vector3.UP * speed * _rng.randf_range(0.5, 0.75)
	a.yaw = atan2(a.vel.x, a.vel.z)
	a.fold = 0.0
	a.dip = 0.0
	a.phase = 1.6
	_to(a, AIR, _rng.randf_range(a.spec.air[0], a.spec.air[1]))
	if Accessibility.reduced_motion:
		a.until = 0.6

func _idle_bird(a: Animal, delta: float) -> void:
	a.fold = move_toward(a.fold, 1.0, delta * 5.0)
	a.amp = move_toward(a.amp, 0.0, delta * 6.0)
	a.pitch = lerp_angle(a.pitch, 0.0, delta * 10.0)
	a.roll = lerp_angle(a.roll, 0.0, delta * 10.0)
	a.yaw = lerp_angle(a.yaw, a.face, minf(1.0, delta * 9.0))
	var wading: bool = a.spec.get("shallows", false)
	var perched := a.pos.y - TileSpace.surface(a.pos.x, a.pos.z) > 0.2
	a.pos.y = a.spot.y
	match a.act:
		1:  # peck: down, hold, up, the whole bird tipping over its feet
			var k := fposmod(a.t * 2.2, 1.0)
			var down := minf(sin(minf(k / 0.6, 1.0) * PI) * 1.6, 1.0)
			a.dip = down * (0.7 if wading else 1.6)
			a.pitch = down * (0.1 if wading else 0.7)
		2:  # a hop
			var k := minf(a.t / 0.26, 1.0)
			a.pos = a.home.lerp(a.spot, k)
			a.pos.y = a.spot.y + sin(k * PI) * 0.14
			a.dip = 0.0
		3:  # a walk, head going
			a.pos = a.pos.move_toward(a.spot, delta * 0.55)
			a.pos.y = TileSpace.surface(a.pos.x, a.pos.z)
			a.dip = maxf(sin(a.t * 11.0), 0.0) * 0.6 - 0.15
			a.amp = 1.0
			a.phase = fposmod(a.phase + delta * 13.0, TAU)
		_:
			a.dip = lerpf(a.dip, -0.1, delta * 6.0)
	if a.t < a.until or Accessibility.reduced_motion:
		return
	var roll := _rng.randf()
	a.t = 0.0
	if roll < 0.38 and not perched:
		a.act = 1
		a.until = _rng.randf_range(0.9, 2.3)
	elif roll < 0.74 and not perched and not wading:
		var walk := roll < 0.64
		var step := Vector3(sin(a.face), 0, cos(a.face)).rotated(Vector3.UP, _rng.randf_range(-1.2, 1.2))
		step *= _rng.randf_range(0.5, 1.3) if walk else _rng.randf_range(0.2, 0.45)
		var to := a.spot + step
		if _free(TileSpace.to_tile(to)) and _roof(to) <= TileSpace.surface(to.x, to.z) + 0.2:
			to.y = TileSpace.surface(to.x, to.z)
			a.face = atan2(step.x, step.z)
			a.home = a.spot
			a.spot = to
			a.act = 3 if walk else 2
			a.until = step.length() / 0.55 if walk else 0.3 + _rng.randf() * 0.5
	else:
		a.act = 0
		a.face += _rng.randf_range(-1.6, 1.6)
		a.until = _rng.randf_range(0.6, 3.0 if not wading else 7.0)

func _fly(a: Animal, delta: float, player: Vector3) -> void:
	var speed: float = a.spec.speed
	var ground := TileSpace.surface(a.pos.x, a.pos.z)
	if a.t > 0.55:
		# Round the roost, each at its own width and height.
		var to := a.group.roost - a.pos
		to.y = 0.0
		var wide := 2.5 + a.seed * 4.0
		var out := clampf((to.length() - wide) / wide, -1.0, 1.0)
		var along := Vector3(-to.z, 0.0, to.x).normalized() * a.group.turn
		var want := (along + to.normalized() * out * 1.6).normalized() * speed * (0.85 + a.seed * 0.3)
		want.y = clampf((ground + float(a.spec.height) * (0.65 + a.seed * 0.55) - a.pos.y) * 1.3, -2.5, 2.8)
		a.vel = a.vel.lerp(want, minf(1.0, delta * 2.0))
	else:
		a.vel.y -= delta * 1.5
	_move_on_wing(a, delta)
	if a.t >= a.until and not _settle(a, player):
		a.until = a.t + 1.5

## Pick somewhere well clear of the player to come down.
func _settle(a: Animal, player: Vector3) -> bool:
	var cell: Cell = _cells.get(a.group.cell)
	var clear: float = float(a.spec.flee) + 3.0
	var roost := a.group.roost
	var anchor := TileSpace.to_tile(roost)
	for i in 8:
		var spot: Variant = _place(cell, a.spec, anchor, _rng) if cell != null else null
		if spot != null and Vector2(spot.x - player.x, spot.z - player.z).length() > clear and _roof(spot) <= spot.y + 0.2:
			a.spot = spot
			a.home = spot
			_to(a, LAND)
			return true
		anchor = TileSpace.to_tile(roost) + Vector2i(_rng.randi_range(-7, 7), _rng.randi_range(-7, 7))
	var from := roost - player
	from.y = 0.0
	a.group.roost = roost + from.normalized() * 6.0
	return false

func _land(a: Animal, delta: float, player: Vector3) -> void:
	if Vector2(a.spot.x - player.x, a.spot.z - player.z).length() < float(a.spec.flee) - 1.0 and a.t > 0.3:
		var from := a.spot - player
		a.group.roost = a.spot + Vector3(from.x, 0, from.z).normalized() * 9.0
		_to(a, AIR, _rng.randf_range(1.5, 3.0))
		return
	var speed: float = a.spec.speed
	var to := a.spot - a.pos
	var flat := Vector2(to.x, to.z).length()
	var want := Vector3(to.x, 0, to.z).normalized() * clampf(flat * 1.1, 0.8, speed)
	want.y = clampf((a.spot.y + minf(flat * 0.5, float(a.spec.height)) - a.pos.y) * 2.4, -3.5, 2.5)
	a.vel = a.vel.lerp(want, minf(1.0, delta * 3.2))
	if flat < 1.4 or a.t > 7.0:
		# The last of it, feet first.
		a.vel = a.vel.lerp(to * 2.6, minf(1.0, delta * 9.0))
	_move_on_wing(a, delta)
	if flat < 1.0:
		a.pitch = lerp_angle(a.pitch, -0.75, minf(1.0, delta * 8.0))
		a.amp = lerpf(a.amp, float(a.spec.amp) * 1.1, delta * 8.0)
	if to.length() >= 0.6 and a.t > 9.0:
		_to(a, AIR, _rng.randf_range(1.0, 2.0))  # that spot cannot be got at: another
		return
	if to.length() < 0.12 or a.t > 9.0:
		a.pos = a.spot
		a.vel = Vector3.ZERO
		a.face = a.yaw
		a.act = 0
		_to(a, IDLE, _rng.randf_range(0.4, 2.0))

## Over what is low enough to go over, round what is not, and never into either.
func _clear_way(a: Animal, delta: float) -> void:
	var level := Vector3(a.vel.x, 0.0, a.vel.z)
	var near := a.pos + level * 0.2
	var ahead := a.pos + level * 0.5
	var top := maxf(_roof(near), _roof(ahead))
	if top > a.pos.y - 0.25:
		if top - TileSpace.surface(ahead.x, ahead.z) > TOO_HIGH:
			for turn: float in [0.8, -0.8, 1.6, -1.6, 2.4, -2.4, PI]:
				var way := level.rotated(Vector3.UP, turn * a.group.turn)
				if _roof(a.pos + way * 0.5) < a.pos.y and _roof(a.pos + way * 0.2) < a.pos.y:
					a.vel.x = way.x
					a.vel.z = way.z
					a.group.roost = a.pos + way.normalized() * 6.0
					break
		else:
			a.vel.y = maxf(a.vel.y, clampf((top + 0.5 - a.pos.y) * 5.0, 0.0, 4.5))
	var step := a.vel * delta
	if _roof(a.pos + step) > (a.pos + step).y + 0.15:
		# Not through it: straight up until it is under the belly.
		a.pos.y += maxf(step.y, 4.0 * delta)
	else:
		a.pos += step

func _move_on_wing(a: Animal, delta: float) -> void:
	_clear_way(a, delta)
	a.pos.y = maxf(a.pos.y, TileSpace.surface(a.pos.x, a.pos.z) - 0.25)
	if _stats and _roof(a.pos) > a.pos.y + 0.2:
		_clips += 1
	var flat := Vector2(a.vel.x, a.vel.z).length()
	var was := a.yaw
	if flat > 0.3:
		a.yaw = lerp_angle(a.yaw, atan2(a.vel.x, a.vel.z), minf(1.0, delta * 8.0))
	var turning := angle_difference(was, a.yaw) / maxf(delta, 0.001)
	a.roll = lerpf(a.roll, clampf(-turning * 0.35, -0.7, 0.7), minf(1.0, delta * 5.0))
	a.pitch = lerp_angle(a.pitch, clampf(-atan2(a.vel.y, maxf(flat, 1.0)) * 0.7, -0.8, 0.6), minf(1.0, delta * 6.0))
	a.fold = move_toward(a.fold, 0.0, delta * 9.0)
	a.dip = lerpf(a.dip, 0.0, delta * 6.0)
	# Hard beating to climb, bursts and glides when level or coming down.
	var climbing := a.vel.y > 0.8 or a.state == AIR and a.t < 1.2
	var burst := sin(a.t * 2.3 + a.seed * TAU) > -0.1
	var beat: float = a.spec.amp if climbing else (float(a.spec.amp) * 0.75 if burst and a.vel.y > -0.8 else 0.06)
	a.amp = lerpf(a.amp, beat, minf(1.0, delta * 9.0))
	if a.amp > 0.2:
		a.phase = fposmod(a.phase + delta * TAU * float(a.spec.flap) * (1.2 if climbing else 1.0), TAU)

# -- beasts --

func _beast(a: Animal, delta: float, player: Vector3) -> void:
	var from := Vector2(a.pos.x - player.x, a.pos.z - player.z)
	var near := from.length()
	var flee: float = a.spec.flee
	a.fold = 1.0
	if near < flee and a.state != FLEE:
		var off := Vector3(from.x, 0, from.y).normalized().rotated(Vector3.UP, _rng.randf_range(-0.6, 0.6))
		a.face = atan2(off.x, off.z)
		_to(a, FLEE, _rng.randf_range(1.8, 3.0))
	elif near < float(a.spec.watch) and a.state in [IDLE, MOVE]:
		a.face = atan2(-from.x, -from.y) if a.kind != "rabbit" else a.face
		_to(a, LOOK, _rng.randf_range(2.0, 4.0))
	var moving := 0.0
	var head := 0.0
	var tail_up := 0.0
	match a.state:
		IDLE:
			# Head down to the grass, up now and then.
			var chew := sin(a.t * 6.0 + a.seed * 9.0) * 0.08
			head = (1.15 if a.kind == "deer" else 0.6) + chew if a.act == 1 else 0.0
			if a.t >= a.until:
				var roll := _rng.randf()
				if roll < (0.3 if a.kind != "rat" else 0.7):
					_wander(a, player)
				else:
					a.act = 1 if roll < 0.8 else 0
					_to(a, IDLE, _rng.randf_range(0.8, 3.5) if a.kind != "rat" else _rng.randf_range(0.3, 1.8))
		LOOK:
			head = -0.25
			if a.kind == "rabbit":
				tail_up = -0.75  # sits up on its haunches
			if a.t >= a.until:
				if near < float(a.spec.watch) and a.kind != "rabbit" and _rng.randf() < 0.4:
					# Had enough of being looked at.
					var off := Vector3(from.x, 0, from.y).normalized().rotated(Vector3.UP, _rng.randf_range(-0.8, 0.8))
					a.face = atan2(off.x, off.z)
					a.spot = a.pos + off * 9.0
					_to(a, MOVE, 6.0)
				else:
					_to(a, IDLE, 1.0)
		MOVE:
			moving = a.spec.amble
			head = 0.1
			var to := a.spot - a.pos
			if Vector2(to.x, to.z).length() < 0.25 or a.t > a.until:
				a.act = 1
				_to(a, IDLE, _rng.randf_range(0.6, 3.0))
			else:
				a.face = atan2(to.x, to.z)
		FLEE:
			moving = a.spec.speed
			if a.t > a.until and near > flee + 4.0:
				# Stops and looks back.
				var back := player - a.pos
				if a.kind != "rat":
					a.face = atan2(back.x, back.z)
				_to(a, LOOK if a.kind != "rat" else IDLE, _rng.randf_range(1.0, 2.5))
	if moving > 0.0:
		moving = _step_on(a, delta, moving)
	a.yaw = lerp_angle(a.yaw, a.face, minf(1.0, delta * (11.0 if moving > 2.0 else 6.0)))
	a.dip = lerpf(a.dip, head, minf(1.0, delta * 7.0))
	var hop: float = a.spec.hop
	var ground := TileSpace.surface(a.pos.x, a.pos.z)
	if moving > 0.0:
		var fast := moving > float(a.spec.amble) * 1.5
		var stride: float = a.spec.stride * (1.0 if fast else 0.6)
		a.gone += moving * delta
		var k := a.gone / stride * PI
		a.pos.y = ground + absf(sin(k)) * hop * (1.0 if fast or a.kind == "rabbit" else 0.25)
		a.pitch = lerp_angle(a.pitch, cos(k) * hop * (0.9 if fast else 0.2) * signf(sin(k) + 0.001), minf(1.0, delta * 14.0))
		a.phase = fposmod(a.gone / stride * TAU * (0.5 if fast else 1.0), TAU)
		a.amp = lerpf(a.amp, 0.85 if fast else 0.45, delta * 10.0)
	else:
		a.pos.y = move_toward(a.pos.y, ground, delta * 2.0)
		a.pitch = lerp_angle(a.pitch, tail_up, minf(1.0, delta * 8.0))
		a.amp = lerpf(a.amp, 0.0, delta * 10.0)

func _wander(a: Animal, player: Vector3) -> void:
	var tile := TileSpace.to_tile(a.pos)
	var walls: bool = a.spec.get("walls", false)
	var far_home := a.pos.distance_to(a.home) > 12.0
	for i in 10:
		var to := tile + Vector2i(_rng.randi_range(-4, 4), _rng.randi_range(-4, 4))
		if far_home:
			to = TileSpace.to_tile(a.pos.move_toward(a.home, 4.0))
		if walls:
			# Along the wall: a straight dash to another tile beside one.
			to = tile + (Vector2i(_rng.randi_range(-4, 4), 0) if i % 2 == 0 else Vector2i(0, _rng.randi_range(-4, 4)))
			if not _by_wall(to):
				continue
		if to == tile or not _free(to):
			continue
		var spot := _at(to, Vector2(_rng.randf_range(-0.3, 0.3), _rng.randf_range(-0.3, 0.3)))
		if walls:
			spot = _at(to) + _wall_side(to)
		if Vector2(spot.x - player.x, spot.z - player.z).length() < float(a.spec.flee) + 1.0:
			continue
		a.spot = spot
		a.act = 0
		_to(a, MOVE, 5.0)
		return
	_to(a, IDLE, 1.0)

## Run the way it faces, turning off what it cannot cross. Returns the speed made.
func _step_on(a: Animal, delta: float, speed: float) -> float:
	for turn: float in [0.0, 0.8, -0.8, 1.6, -1.6, 2.4, -2.4]:
		var heading := a.face + turn * a.group.turn
		var way := Vector3(sin(heading), 0, cos(heading))
		if _free(TileSpace.to_tile(a.pos + way * 0.55)):
			a.face = heading
			a.pos.x += way.x * speed * delta
			a.pos.z += way.z * speed * delta
			return speed
	return 0.0

# ---- water ----

func _water(delta: float, player: Vector3) -> void:
	_until_fish -= delta
	if _until_fish <= 0.0 and not Accessibility.reduced_motion:
		_until_fish = _rng.randf_range(0.3, 1.6)
		var here := TileSpace.to_tile(player)
		for i in 24:
			var tile := here + Vector2i(_rng.randi_range(-18, 18), _rng.randi_range(-12, 22))
			if not _wet(tile):
				continue
			var at := _at(tile, Vector2(_rng.randf_range(-0.3, 0.3), _rng.randf_range(-0.3, 0.3))) + Vector3.UP * 0.02
			var open := _wet(tile + Vector2i.LEFT) and _wet(tile + Vector2i.RIGHT) and _wet(tile + Vector2i.UP) and _wet(tile + Vector2i.DOWN)
			if open and _rng.randf() < 0.3 and _jumps.size() < 3:
				var heading := _rng.randf() * TAU
				_jumps.append({"from": at, "way": Vector3(sin(heading), 0, cos(heading)) * 0.9, "t": 0.0, "yaw": heading,
						"high": _rng.randf_range(0.5, 0.9)})
			_ring(at, _rng.randf())
			break
	var drawn := 0
	for i in range(_jumps.size() - 1, -1, -1):
		var jump: Dictionary = _jumps[i]
		jump.t += delta / 0.75
		if jump.t >= 1.0:
			_ring(jump.from + jump.way, 1.0)
			_jumps.remove_at(i)
			continue
		var k: float = jump.t
		var at: Vector3 = jump.from + jump.way * k + Vector3.UP * (sin(k * PI) * jump.high - 0.08)
		_fish.set_instance_transform(drawn, Transform3D(Basis.from_euler(Vector3(lerpf(-1.1, 1.1, k), jump.yaw, sin(k * 14.0) * 0.3), EULER_ORDER_YXZ).scaled(Vector3.ONE * 1.3), at))
		_fish.set_instance_custom_data(drawn, Color(0, 0, 0, 0))
		drawn += 1
	_fish.visible_instance_count = drawn

func _ring(at: Vector3, size: float) -> void:
	_rings.visible_instance_count = _rings.instance_count
	_rings.set_instance_transform(_ring_next, Transform3D(Basis(), at))
	_rings.set_instance_custom_data(_ring_next, Color(_clock, size, 0, 0))
	_ring_next = (_ring_next + 1) % _rings.instance_count

# ---- moths, fireflies, leaves, bats ----

func _glints(player: Vector3) -> void:
	if Accessibility.reduced_motion:
		for many: MultiMesh in [_moths, _flies, _bats]:
			if many != null:
				many.visible_instance_count = 0
		return
	var lamps: Array[Vector3] = []
	var glow: Array[Vector3] = []
	var centre := Vector2i((Vector2(player.x, -player.z) / CELL).floor())
	for dx in range(-2, 3):
		for dy in range(-2, 3):
			var cell: Cell = _cells.get(centre + Vector2i(dx, dy))
			if cell == null or not cell.peopled:
				continue
			lamps.append_array(cell.lamps)
			glow.append_array(cell.glow)
	if _data.get("moths", false):
		_hang(_moths, lamps, player, 26.0, 3 if _level == 2 else 2)
	_hang(_flies, glow, player, 33.0, 4 if _level == 2 else 2)
	if _bats == null:
		return
	var i := 0
	for roost: Dictionary in _data.get("bats", []):
		if Vector2(roost.at[0] - player.x, -roost.at[1] - player.z).length() > 80.0 or _level < 2:
			continue
		var at := _at(Vector2i(roost.at[0], roost.at[1])) + Vector3.UP * float(roost.up)
		for n in int(roost.count):
			var rng := RandomNumberGenerator.new()
			rng.seed = hash("bat %d %d %d" % [roost.at[0], roost.at[1], n])
			_bats.set_instance_transform(i, Transform3D(Basis(), at))
			_bats.set_instance_custom_data(i, Color(rng.randf(), rng.randf(), rng.randf(), rng.randf()))
			i += 1
	_bats.visible_instance_count = i

## `each` of a swarm at the nearest of `spots`, within `reach`; each spot's own are always the same.
func _hang(many: MultiMesh, spots: Array[Vector3], player: Vector3, reach: float, each: int) -> void:
	var near := spots.filter(func(p: Vector3) -> bool: return Vector2(p.x - player.x, p.z - player.z).length() < reach)
	near.sort_custom(func(a: Vector3, b: Vector3) -> bool: return a.distance_squared_to(player) < b.distance_squared_to(player))
	var i := 0
	var rng := RandomNumberGenerator.new()
	for spot: Vector3 in near:
		if i + each > many.instance_count:
			break
		rng.seed = hash(spot)
		for n in each:
			many.set_instance_transform(i, Transform3D(Basis(), spot))
			many.set_instance_custom_data(i, Color(rng.randf(), rng.randf(), rng.randf(), rng.randf()))
			i += 1
	many.visible_instance_count = i
