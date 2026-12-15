extends Node3D
## Debug pictures laid over the world, each switched on its own: the tile grid, what blocks, the path to the pointer,
## entity ids and how far the server shows things. All from what the client already has; the server is not asked.

signal changed

const TileSpace := preload("res://scripts/tile_space.gd")

## `name -> what the settings screen calls it`, in the order shown.
const NAMES := {
	"grid": "Tile grid",
	"collision": "Collision",
	"path": "Path to the pointer",
	"ids": "Entity ids",
	"interest": "Interest radius",
	"spawns": "NPC spawns, wander and leash",
	"height": "Terrain height",
	"chunks": "Map squares loaded",
	"ui": "UI inspector",
}

## `CollisionFlags` in `shared`, as the bits come.
const BLOCKED := 1
const WALLS := {  # bit -> the edge's two corners, from the tile's south-west one
	2: [Vector2(0, 1), Vector2(1, 1)], 4: [Vector2(1, 0), Vector2(1, 1)],
	8: [Vector2(0, 0), Vector2(1, 0)], 16: [Vector2(0, 0), Vector2(0, 1)],
}
const CORNERS := {32: Vector2(1, 1), 64: Vector2(1, 0), 128: Vector2(0, 0), 256: Vector2(0, 1)}
const WATER := 1024

## `MapView.square_states()` -> the colour a square's border is drawn in.
const CHUNK_COLOURS := {
	"shown": Color(0.3, 1.0, 0.4, 0.95), "built": Color(0.3, 0.9, 1.0, 0.95), "building": Color(1.0, 0.85, 0.2, 0.95),
	"waiting": Color(1.0, 1.0, 1.0, 0.8), "none": Color(0.5, 0.5, 0.5, 0.5),
}

## Tiles drawn each way from the player.
const REACH := 17
## Clear of the ground, so the lines are not lost in it.
const LIFT := 0.06
const WALL_HEIGHT := 0.9
## Metres of height between contour lines.
const CONTOUR := 0.5
## The heights the colours run between (blue to red), in metres; the ground in the content stays within them.
const HEIGHT_LOW := -1.5
const HEIGHT_HIGH := 4.0

var _on := {}  # name -> true
var _meshes := {}  # name -> MeshInstance3D
var _built := {}  # name -> what it was last built for
var _labels := {}  # key -> Label3D
var _square_labels := {}  # Vector2i square -> Label3D lying on the ground

func _init() -> void:
	var material := StandardMaterial3D.new()
	material.shading_mode = BaseMaterial3D.SHADING_MODE_UNSHADED
	material.vertex_color_use_as_albedo = true
	material.transparency = BaseMaterial3D.TRANSPARENCY_ALPHA
	material.cull_mode = BaseMaterial3D.CULL_DISABLED
	for name: String in ["grid", "collision", "path", "interest", "spawns", "height", "chunks"]:
		var mesh := MeshInstance3D.new()
		mesh.mesh = ImmediateMesh.new()
		mesh.material_override = material
		mesh.cast_shadow = GeometryInstance3D.SHADOW_CASTING_SETTING_OFF
		add_child(mesh)
		_meshes[name] = mesh

func is_on(name: String) -> bool:
	return _on.has(name)

func set_on(name: String, on: bool) -> void:
	if not NAMES.has(name) or on == _on.has(name):
		return
	if on:
		_on[name] = true
	else:
		_on.erase(name)
		_built.erase(name)
		if _meshes.has(name):
			_meshes[name].mesh.clear_surfaces()
		if name == "ids":
			_label({})
		if name == "chunks":
			_square_names({})
	changed.emit()

func shown() -> Array:
	return NAMES.keys().filter(is_on)

## Called each frame. `library` is the loaded `ContentLibrary`; `own` the player's tile, `pointer` the tile under the
## mouse or null, `ids` what to write where, as `key -> [text, world position]`.
func update(library: RefCounted, own: Vector2i, level: int, pointer: Variant, ids: Dictionary, squares := {}) -> void:
	var here := [own, level]
	if is_on("grid") and _built.get("grid") != here:
		_built.grid = here
		_grid(own)
	if is_on("collision") and _built.get("collision") != here and library != null:
		_built.collision = here
		_collision(library, own, level)
	if is_on("interest") and _built.get("interest") != here and library != null:
		_built.interest = here
		_interest(library.interest_radius(), own)
	if is_on("spawns") and _built.get("spawns") != here and library != null:
		_built.spawns = here
		_spawns(library, own, level)
	if is_on("height") and _built.get("height") != here:
		_built.height = here
		_height(own)
	if is_on("chunks") and _built.get("chunks") != [squares, level]:
		_built.chunks = [squares.duplicate(), level]
		_chunks(squares)
	var route := [own, level, pointer]
	if is_on("path") and _built.get("path") != route and library != null:
		_built.path = route
		_path(library, own, level, pointer)
	if is_on("ids"):
		_label(ids)

## A point on the ground, in tiles east and north (whole numbers are corners).
static func _point(at: Vector2, lift := LIFT) -> Vector3:
	return Vector3(at.x, TileSpace.surface(at.x, -at.y) + lift, -at.y)

func _begin(name: String, kind: Mesh.PrimitiveType) -> ImmediateMesh:
	var mesh: ImmediateMesh = _meshes[name].mesh
	mesh.surface_begin(kind)
	return mesh

static func _line(mesh: ImmediateMesh, from: Vector2, to: Vector2, colour: Color, lift := LIFT) -> void:
	mesh.surface_set_color(colour)
	mesh.surface_add_vertex(_point(from, lift))
	mesh.surface_set_color(colour)
	mesh.surface_add_vertex(_point(to, lift))

static func _quad(mesh: ImmediateMesh, corners: Array, colour: Color) -> void:
	for i: int in [0, 1, 2, 0, 2, 3]:
		mesh.surface_set_color(colour)
		mesh.surface_add_vertex(corners[i])

func _grid(own: Vector2i) -> void:
	_meshes.grid.mesh.clear_surfaces()
	var mesh := _begin("grid", Mesh.PRIMITIVE_LINES)
	var colour := Color(1.0, 1.0, 1.0, 0.28)
	var low := own - Vector2i(REACH, REACH)
	var high := own + Vector2i(REACH + 1, REACH + 1)
	# A tile at a time, so the lines follow the ground.
	for x in range(low.x, high.x + 1):
		for y in range(low.y, high.y):
			_line(mesh, Vector2(x, y), Vector2(x, y + 1), colour)
	for y in range(low.y, high.y + 1):
		for x in range(low.x, high.x):
			_line(mesh, Vector2(x, y), Vector2(x + 1, y), colour)
	mesh.surface_end()

func _collision(library: RefCounted, own: Vector2i, level: int) -> void:
	_meshes.collision.mesh.clear_surfaces()
	var quads := []  # [corners, colour]
	for x in range(own.x - REACH, own.x + REACH + 1):
		for y in range(own.y - REACH, own.y + REACH + 1):
			var flags: int = library.collision_flags(Vector2i(x, y), level)
			if flags == 0:
				continue
			var base := Vector2(x, y)
			if flags & (BLOCKED | WATER):
				var colour := Color(0.2, 0.5, 1.0, 0.32) if flags & WATER else Color(1.0, 0.2, 0.15, 0.32)
				quads.append([[_point(base + Vector2(0.06, 0.06)), _point(base + Vector2(0.94, 0.06)),
					_point(base + Vector2(0.94, 0.94)), _point(base + Vector2(0.06, 0.94))], colour])
			var wall := Color(1.0, 0.85, 0.2, 0.55)
			for bit: int in WALLS:
				if flags & bit:
					var from: Vector2 = base + WALLS[bit][0]
					var to: Vector2 = base + WALLS[bit][1]
					quads.append([[_point(from), _point(to), _point(to, WALL_HEIGHT), _point(from, WALL_HEIGHT)], wall])
			for bit: int in CORNERS:
				if flags & bit:
					var at: Vector2 = base + CORNERS[bit]
					var side := Vector2(0.08, 0.0)
					quads.append([[_point(at - side), _point(at + side), _point(at + side, WALL_HEIGHT),
						_point(at - side, WALL_HEIGHT)], wall])
	if quads.is_empty():
		return
	var mesh := _begin("collision", Mesh.PRIMITIVE_TRIANGLES)
	for quad: Array in quads:
		_quad(mesh, quad[0], quad[1])
	mesh.surface_end()

## Ground height near the player two ways: tiles tinted from blue (low) through green to red (high) on a fixed scale, and a white
## contour line at every `CONTOUR` metres of height, bolder at every fourth. The lines read where colours would blur.
func _height(own: Vector2i) -> void:
	_meshes.height.mesh.clear_surfaces()
	var low := own - Vector2i(REACH, REACH)
	var high := own + Vector2i(REACH + 1, REACH + 1)
	var triangles: Array = []  # three {at: Vector2, h: float}
	for x in range(low.x, high.x):
		for y in range(low.y, high.y):
			var sw := _corner(x, y)
			var se := _corner(x + 1, y)
			var ne := _corner(x + 1, y + 1)
			var nw := _corner(x, y + 1)
			triangles.append([sw, se, nw])  # the split the ground mesh uses
			triangles.append([ne, nw, se])
	var fill := _begin("height", Mesh.PRIMITIVE_TRIANGLES)
	for triangle: Array in triangles:
		var mean: float = (triangle[0].h + triangle[1].h + triangle[2].h) / 3.0
		# A fixed scale, so a height is always the same colour wherever you stand; level ground is barely tinted.
		var t := clampf((mean - HEIGHT_LOW) / (HEIGHT_HIGH - HEIGHT_LOW), 0.0, 1.0)
		var colour := Color.from_hsv(0.66 * (1.0 - t), 0.85, 1.0, 0.1 + 0.35 * minf(absf(mean) / 0.75, 1.0))
		for corner: Dictionary in triangle:
			fill.surface_set_color(colour)
			fill.surface_add_vertex(_point(corner.at))
	fill.surface_end()
	var segments: Array = []  # [from, to, strong]
	for triangle: Array in triangles:
		var bottom: float = minf(triangle[0].h, minf(triangle[1].h, triangle[2].h))
		var top: float = maxf(triangle[0].h, maxf(triangle[1].h, triangle[2].h))
		for step in range(ceili(bottom / CONTOUR - 0.0001), floori(top / CONTOUR + 0.0001) + 1):
			var level: float = step * CONTOUR
			var ends := []
			for pair: Array in [[0, 1], [1, 2], [2, 0]]:
				var a: Dictionary = triangle[pair[0]]
				var b: Dictionary = triangle[pair[1]]
				if (a.h < level) != (b.h < level):
					ends.append(a.at.lerp(b.at, (level - a.h) / (b.h - a.h)))
			if ends.size() == 2:
				segments.append([ends[0], ends[1], step % 4 == 0])
	if segments.is_empty():  # level ground has no contours, and an empty surface is an engine error
		return
	var lines := _begin("height", Mesh.PRIMITIVE_LINES)
	for segment: Array in segments:
		_line(lines, segment[0], segment[1], Color(1.0, 1.0, 1.0, 1.0 if segment[2] else 0.65), LIFT * 2.0)
	lines.surface_end()

func _corner(x: int, y: int) -> Dictionary:
	return {"at": Vector2(x, y), "h": TileSpace.corner(x, y)}

## The border of each map square the map view knows about, coloured by where it is in being built: green drawn, cyan
## built and waiting, yellow being built, white wanted but not started, grey with no map. `squares` is
## `MapView.square_states()`.
func _chunks(squares: Dictionary) -> void:
	_meshes.chunks.mesh.clear_surfaces()
	_square_names(squares)
	if squares.is_empty():
		return
	var mesh := _begin("chunks", Mesh.PRIMITIVE_LINES)
	var size := 64
	for square: Vector2i in squares:
		var colour: Color = CHUNK_COLOURS[squares[square]]
		var origin := square * size
		for i in size:
			for edge: Array in [[Vector2(i, 0), Vector2(i + 1, 0)], [Vector2(i, size), Vector2(i + 1, size)],
					[Vector2(0, i), Vector2(0, i + 1)], [Vector2(size, i), Vector2(size, i + 1)]]:
				_line(mesh, Vector2(origin) + edge[0], Vector2(origin) + edge[1], colour, LIFT * 3.0)
	mesh.surface_end()

## A very faint "x, y" lying on the ground in the middle of each square.
func _square_names(squares: Dictionary) -> void:
	for square: Vector2i in _square_labels.keys():
		if not squares.has(square):
			_square_labels[square].queue_free()
			_square_labels.erase(square)
	for square: Vector2i in squares:
		if _square_labels.has(square):
			continue
		var label := Label3D.new()
		label.text = "%d, %d" % [square.x, square.y]
		label.font_size = 256
		label.pixel_size = 0.016
		label.double_sided = true
		label.shaded = false
		label.no_depth_test = true  # drawn over terrain and objects, which would otherwise hide it
		label.render_priority = 10
		label.outline_render_priority = 9
		label.modulate = Color(1.0, 1.0, 1.0, 0.13)
		label.outline_modulate = Color(0.0, 0.0, 0.0, 0.13)
		label.outline_size = 24
		label.rotation.x = -PI / 2.0  # flat, readable from above with north up
		add_child(label)
		label.position = _point(Vector2(square * 64) + Vector2(32.0, 32.0), LIFT * 4.0)
		_square_labels[square] = label

## The square things come into view in, and the larger one they are dropped beyond.
func _interest(radius: Vector2i, own: Vector2i) -> void:
	_meshes.interest.mesh.clear_surfaces()
	var mesh := _begin("interest", Mesh.PRIMITIVE_LINES)
	for ring: Array in [[radius.x, Color(0.3, 1.0, 0.5, 0.9)], [radius.y, Color(0.3, 1.0, 0.5, 0.45)]]:
		var low := own - Vector2i(ring[0], ring[0])
		var high := own + Vector2i(ring[0] + 1, ring[0] + 1)
		for x in range(low.x, high.x):
			_line(mesh, Vector2(x, low.y), Vector2(x + 1, low.y), ring[1])
			_line(mesh, Vector2(x, high.y), Vector2(x + 1, high.y), ring[1])
		for y in range(low.y, high.y):
			_line(mesh, Vector2(low.x, y), Vector2(low.x, y + 1), ring[1])
			_line(mesh, Vector2(high.x, y), Vector2(high.x, y + 1), ring[1])
	mesh.surface_end()

## Each placed NPC's home tile (a cross), how far it strolls (yellow) and how far a fighter chases before giving up (red),
## for the map squares around `own`.
func _spawns(library: RefCounted, own: Vector2i, level: int) -> void:
	_meshes.spawns.mesh.clear_surfaces()
	var mesh := _begin("spawns", Mesh.PRIMITIVE_LINES)
	var here := Vector2i(floori(own.x / 64.0), floori(own.y / 64.0))
	for sx in range(here.x - 1, here.x + 2):
		for sy in range(here.y - 1, here.y + 2):
			for npc: Dictionary in library.square(Vector2i(sx, sy), level).get("npcs", []):
				var home := Vector2(npc.x, npc.y)
				_line(mesh, home + Vector2(0.2, 0.2), home + Vector2(0.8, 0.8), Color(1.0, 0.3, 0.9, 0.95))
				_line(mesh, home + Vector2(0.2, 0.8), home + Vector2(0.8, 0.2), Color(1.0, 0.3, 0.9, 0.95))
				if npc.wander > 0:
					_box(mesh, home, npc.wander, Color(1.0, 0.85, 0.2, 0.9))
				if npc.leash > 0:
					_box(mesh, home, npc.leash, Color(1.0, 0.25, 0.2, 0.55))
	mesh.surface_end()

## The outline of the tiles within `radius` of `home`.
static func _box(mesh: ImmediateMesh, home: Vector2, radius: int, colour: Color) -> void:
	var low := home - Vector2(radius, radius)
	var high := home + Vector2(radius + 1, radius + 1)
	_line(mesh, low, Vector2(high.x, low.y), colour)
	_line(mesh, Vector2(high.x, low.y), high, colour)
	_line(mesh, high, Vector2(low.x, high.y), colour)
	_line(mesh, Vector2(low.x, high.y), low, colour)

func _path(library: RefCounted, own: Vector2i, level: int, pointer: Variant) -> void:
	_meshes.path.mesh.clear_surfaces()
	if pointer == null:
		return
	var steps: PackedVector2Array = library.path(own, pointer, level)
	if steps.is_empty():
		return
	var mesh := _begin("path", Mesh.PRIMITIVE_LINES)
	var colour := Color(0.35, 0.85, 1.0, 0.95)
	var middle := Vector2(0.5, 0.5)
	var from := Vector2(own) + middle
	for step in steps:
		var to := step + middle
		_line(mesh, from, to, colour, LIFT * 2.0)
		# A mark on each tile walked through.
		_line(mesh, to - Vector2(0.1, 0.0), to + Vector2(0.1, 0.0), colour, LIFT * 2.0)
		_line(mesh, to - Vector2(0.0, 0.1), to + Vector2(0.0, 0.1), colour, LIFT * 2.0)
		from = to
	mesh.surface_end()

func _label(ids: Dictionary) -> void:
	for key: Variant in _labels.keys():
		if not ids.has(key):
			_labels[key].queue_free()
			_labels.erase(key)
	for key: Variant in ids:
		var label: Label3D = _labels.get(key)
		if label == null:
			label = Label3D.new()
			label.billboard = BaseMaterial3D.BILLBOARD_ENABLED
			label.no_depth_test = true
			label.fixed_size = true
			label.pixel_size = 0.0008
			label.font_size = 22
			label.offset = Vector2(0.0, -20.0)  # under the feet, clear of the names overhead
			label.outline_size = 8
			label.modulate = Color(0.6, 1.0, 0.7)
			add_child(label)
			_labels[key] = label
		label.text = ids[key][0]
		label.position = ids[key][1]

## What the id labels say now, for the smoke test.
func label_texts() -> Array:
	return _labels.values().map(func(l: Label3D) -> String: return l.text)

## How many surfaces a picture has, for the smoke test.
func drawn(name: String) -> int:
	return _meshes[name].mesh.get_surface_count()
