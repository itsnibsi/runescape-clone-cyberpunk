extends Node3D
## The small lives of the world, so far one: pigeons that peck about and burst up when walked at. Looks only: nothing
## here can be clicked, blocks a tile or is known to the server. Where they are is `client/wildlife/wildlife.json`; the
## model is `tools/blender/neon/fauna.py`. See `docs/design/maps.md` > Wildlife.
const TileSpace := preload("res://scripts/tile_space.gd")
const AreaLook := preload("res://scripts/area_look.gd")
const Models := preload("res://scripts/models.gd")
const Accessibility := preload("res://scripts/ui/accessibility.gd")
const CREATURE := preload("res://wildlife/creature.gdshader")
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

enum { IDLE, STARTLE, AIR, LAND }

## What may be perched on, by the start of an object's key after `object.`.
const PERCHES := ["shed_wall", "house_wall", "rock_wall", "hedge", "chain_fence", "footing_fence", "wire_fence",
	"footing_post", "power_pole", "container_", "cargo_stack", "grey_cargo", "crate", "rusty_drum", "street_lamp",
	"lamp_low", "bench", "hay_bales", "line_barrier", "road_barrier", "stump", "fallen_log", "battery_wall", "scrap_wall"]

## How each model is jointed (metres): wing root out and up, hips (and that the legs tuck in flight), neck.
const BODIES := {
	"pigeon": {"shoulder": 0.076, "shoulder_y": 0.226, "hip": Vector2(0.115, 1), "neck": Vector2(0.23, 0.105)},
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
	var owed := 0.0  # seconds not yet lived
	var turn := 0  # which frame of four it is thought about on, when calm

class Group:
	var cell: Vector2i
	var roost := Vector3.ZERO
	var turn := 1.0
	var animals: Array[Animal] = []

class Cell:
	var perches: Array[Vector3] = []
	var group_list: Array[Group] = []
	var peopled := false

var world: Node3D
## Average time a frame of this costs, microseconds (`--wildlife-stats` prints it).
var cost_usec := 0.0

var _data := {}
var _map: Node3D
var _library: RefCounted
var _cells := {}  # Vector2i -> Cell
var _rows := {}  # map square -> its ground rows, [] where there is none
var _indexing: Variant = null  # {square, objects, next}
var _perchable := {}  # map object key -> whether it can be perched on
var _tops := {}  # object key -> the model's box, or null
var _rng := RandomNumberGenerator.new()
var _swarm := {}  # species -> MultiMesh
var _drawn := {}  # species -> instances this frame
var _materials: Array[ShaderMaterial] = []
var _last := Vector3(1e9, 0, 0)
var _frame := 0
var _parts := [0, 0]  # microseconds: peopling, living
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
		_swarm[kind] = _many(_mesh(spec.model), _creature(spec.model), 64)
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

func _creature(model: String) -> ShaderMaterial:
	var material := ShaderMaterial.new()
	material.shader = CREATURE
	material.set_shader_parameter("fade", FADE)
	material.set_shader_parameter("lift", 0.09)
	for part: String in BODIES[model]:
		material.set_shader_parameter(part, BODIES[model][part])
	_materials.append(material)
	return material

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
	if _stats and not jumped:
		_parts[0] += t1 - t0
		_parts[1] += Time.get_ticks_usec() - t1
		_worst = maxi(_worst, Time.get_ticks_usec() - t0)
	for material in _materials:
		material.set_shader_parameter("player", player)
	var used := Time.get_ticks_usec() - began
	cost_usec = lerpf(cost_usec, used, 0.02)
	if _stats:
		_stat_frames += 1
		_stat_usec += used
		if _stat_frames == 300:
			var animals := 0
			for kind: String in _swarm:
				animals += _swarm[kind].visible_instance_count
			print("WILDLIFE %.0f us a frame (people %d, live %d; worst %d), %d animals" % [_stat_usec / 300.0,
					_parts[0] / 300, _parts[1] / 300, _worst, animals])
			_parts = [0, 0]
			_worst = 0
			_stat_frames = 0
			_stat_usec = 0

func _forget() -> void:
	_cells.clear()
	_rows.clear()
	_indexing = null
	_last = Vector3(1e9, 0, 0)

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
		if not _can_perch(placed.key):
			continue
		var tile := Vector2i(placed.x, placed.y)
		var cell := _cell(Vector2i(floori(tile.x / float(CELL)), floori(tile.y / float(CELL))))
		var box: Variant = _box(placed.key)
		if box == null:
			continue
		var stands: Transform3D = _map.standing(placed, TileSpace.ground(Vector2(tile) + Vector2(0.5, 0.5)))
		var top: Vector3 = stands * Vector3(box.get_center().x, box.end.y, box.get_center().z)
		if top.y < 6.0:
			cell.perches.append(top)
	_indexing.next = end
	if end < objects.size():
		return false
	_rows[square] = _indexing.data.rows
	_indexing = null
	return true

func _can_perch(object: String) -> bool:
	if not _perchable.has(object):
		var key := object.trim_prefix("object.")
		_perchable[object] = PERCHES.any(func(kind: String) -> bool: return key.begins_with(kind))
	return _perchable[object]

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
	var corner := key * CELL
	var rng := RandomNumberGenerator.new()
	rng.seed = hash("cell %d %d" % [key.x, key.y])
	# A look at the cell through a scatter of its tiles.
	var open: Array[Vector2i] = []
	for i in 56:
		var tile := corner + Vector2i(rng.randi_range(0, CELL - 1), rng.randi_range(0, CELL - 1))
		if _free(tile) and _letter(tile) != "":
			open.append(tile)
	var town := _town(corner + Vector2i.ONE * (CELL / 2))
	for kind: String in _data.species:
		var spec: Dictionary = _data.species[kind]
		var own_rng := RandomNumberGenerator.new()
		own_rng.seed = hash("%s %d %d" % [kind, key.x, key.y])
		for flock: Dictionary in _data.get("flocks", []):
			if flock.species == kind and Vector2i(floori(flock.at[0] / float(CELL)), floori(flock.at[1] / float(CELL))) == key:
				_gather(cell, key, kind, spec, Vector2i(flock.at[0], flock.at[1]), int(flock.count), own_rng)
		var chance: float = spec.chance * (0.55 if _level == 1 else 1.0)
		if own_rng.randf() > chance:
			continue
		var where: String = spec.where
		if where == "town" and not town or where == "wild" and town:
			continue
		var places: Array[Vector2i] = []
		for tile in open:
			if String(spec.ground).contains(_letter(tile)):
				places.append(tile)
		if places.is_empty():
			continue
		var count := own_rng.randi_range(int(spec.group[0]), int(spec.group[1]))
		if _level == 1:
			count = ceili(count / 2.0)
		_gather(cell, key, kind, spec, places[own_rng.randi_range(0, places.size() - 1)], count, own_rng)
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
		animal.until = rng.randf_range(0.2, 2.5)
		animal.phase = rng.randf() * TAU
		group.animals.append(animal)
	if not group.animals.is_empty():
		cell.group_list.append(group)
## Somewhere for one of a group to be: on something low to perch on, or on the ground near `anchor`.
func _place(cell: Cell, spec: Dictionary, anchor: Vector2i, rng: RandomNumberGenerator) -> Variant:
	if rng.randf() < float(spec.perch):
		var near := cell.perches.filter(func(p: Vector3) -> bool: return Vector2(p.x - anchor.x, -p.z - anchor.y).length() < 9.0)
		if not near.is_empty():
			return near[rng.randi_range(0, near.size() - 1)]
	for i in 12:
		var tile := anchor + Vector2i(rng.randi_range(-3, 3), rng.randi_range(-3, 3))
		if _free(tile):
			return _at(tile, Vector2(rng.randf_range(-0.35, 0.35), rng.randf_range(-0.35, 0.35)))
	return null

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
				# What is standing about, out of the way, is thought about every fourth frame.
				a.owed += delta
				var calm: bool = a.state == IDLE and (away > 12.0 or a.act == 0 and away > 8.0)
				if not calm or (_frame + a.turn) % 4 == 0:
					a.t += a.owed
					_bird(a, a.owed, player)
					a.owed = 0.0
				var many: MultiMesh = _swarm[a.kind]
				var i: int = _drawn[a.kind]
				if i >= many.instance_count:
					continue
				var basis := Basis.from_euler(Vector3(a.pitch, a.yaw, a.roll), EULER_ORDER_YXZ)
				many.set_instance_transform(i, Transform3D(basis.scaled_local(Vector3.ONE * float(a.spec.get("scale", 1.0))), a.pos))
				many.set_instance_custom_data(i, Color(a.phase, a.amp, a.fold, a.dip))
				_drawn[a.kind] = i + 1
	for kind: String in _swarm:
		_swarm[kind].visible_instance_count = _drawn[kind]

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
	# Where they mean to make for: the far side of where they were from you.
	var from := a.pos - player
	from.y = 0.0
	var off := from.normalized().rotated(Vector3.UP, _rng.randf_range(-0.7, 0.7)) * _rng.randf_range(8.0, 13.0)
	a.group.roost = Vector3(a.pos.x + off.x, a.pos.y, a.pos.z + off.z)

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
	var perched := a.pos.y - TileSpace.surface(a.pos.x, a.pos.z) > 0.2
	a.pos.y = a.spot.y
	match a.act:
		1:  # peck, twice or thrice
			var beat := absf(sin(a.t * 9.0))
			a.dip = beat * 1.5
			a.pitch = beat * 0.35
		2:  # a hop
			var k := minf(a.t / 0.26, 1.0)
			a.pos = a.home.lerp(a.spot, k)
			a.pos.y = a.spot.y + sin(k * PI) * 0.14
			a.dip = 0.0
		_:
			a.dip = lerpf(a.dip, -0.1, delta * 6.0)
	if a.t < a.until or Accessibility.reduced_motion:
		return
	var roll := _rng.randf()
	a.t = 0.0
	if roll < 0.38 and not perched:
		a.act = 1
		a.until = _rng.randf_range(0.7, 1.6)
	elif roll < 0.62 and not perched:
		var step := Vector3(sin(a.face), 0, cos(a.face)).rotated(Vector3.UP, _rng.randf_range(-1.0, 1.0)) * _rng.randf_range(0.2, 0.45)
		var to := a.spot + step
		if _free(TileSpace.to_tile(to)):
			to.y = TileSpace.surface(to.x, to.z)
			a.face = atan2(step.x, step.z)
			a.home = a.spot
			a.spot = to
			a.act = 2
			a.until = 0.3 + _rng.randf() * 0.5
	else:
		a.act = 0
		a.face += _rng.randf_range(-1.6, 1.6)
		a.until = _rng.randf_range(0.6, 3.0)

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
		if spot != null and Vector2(spot.x - player.x, spot.z - player.z).length() > clear:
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
	if to.length() < 0.12 or a.t > 11.0:
		a.pos = a.spot
		a.vel = Vector3.ZERO
		a.face = a.yaw
		a.act = 0
		_to(a, IDLE, _rng.randf_range(0.4, 2.0))

func _move_on_wing(a: Animal, delta: float) -> void:
	a.pos += a.vel * delta
	a.pos.y = maxf(a.pos.y, TileSpace.surface(a.pos.x, a.pos.z) - 0.25)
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
