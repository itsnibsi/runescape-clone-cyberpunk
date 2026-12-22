extends Control
## Developer tool (`::plan`): the built world from above as a flat, color-coded plan, to hold up against a place's
## blueprint. Drawn from the map files and the models' own footprints, so it shows what is really there. Drag to pan,
## scroll to zoom, Esc or `::plan` to close. North is up.

const MapView := preload("res://scripts/map_view.gd")
const Models := preload("res://scripts/models.gd")
const UiTheme := preload("res://scripts/ui/ui_theme.gd")

const GROUND := {
	"m": Color("39432c"), "d": Color("5a4a37"), "g": Color("66635b"), "c": Color("8a877f"), "a": Color("3b3c42"), "p": Color("74777c"), "w": Color("2f5d78"),
}
## `kind -> [legend, color]`, in the order drawn (later on top).
const KINDS := {
	"plant": ["Trees and bushes", Color("5f8a3c")],
	"prop": ["Props and clutter", Color("8d8779")],
	"yard": ["Industry, salvage, vehicles", Color("a9713a")],
	"track": ["The Line", Color("e07b39")],
	"wall": ["Walls and fences", Color("d9d2c0")],
	"cargo": ["Cargo", Color("3fa796")],
	"building": ["Buildings", Color("c4533f")],
	"light": ["Lights", Color("f2d15c")],
	"use": ["Things you can use", Color("b06fd8")],
}
const NPC := Color("5fd0ff")
const FACING := Color("ff3fa4")
## Objects with one side meant to be seen get an arrow out of it (a model's front is its +Z): a key containing any of these.
const HAS_FRONT: Array[String] = [
	"screen", "terminal", "vending", "timetable", "station_", "billboard", "_sign", "banner", "poster", "camera", "lamp",
]
## Meant to be seen from behind as well.
const TWO_SIDED: Array[String] = ["billboard"]
const WARN := Color("ff2a2a")
## How far in front of a thing, in metres, a wall counts as being in its face.
const CLEAR := 1.5
const BY_CATEGORY := {
	"plants": "plant", "props": "prop", "clutter": "prop", "industry": "yard", "salvage": "yard", "vehicles": "yard",
	"rail": "track", "walls": "wall", "fences": "wall", "cargo": "cargo", "buildings": "building", "lights": "light",
	"station": "use", "tech": "use",
}
## The grey boxes of a place being laid out are all in one category; their keys say what they stand for.
const BY_KEY := {"object.grey_cargo": "cargo", "object.grey_wall": "wall", "object.grey_tunnel": "track"}
## Not drawn: the invisible blockers under a building that sits at an angle, and the power lines overhead.
const HIDDEN: Array[String] = ["object.grey_block", "object.pylon"]
const UNNAMED: Array[String] = ["object.grey_awning"]
const SQUARE := 64
## How many map squares each way from the middle are read.
const REACH := 2

var _library: RefCounted
var _level := 0
var _centre := Vector2.ZERO  # tiles east and north
var _zoom := 9.0  # pixels a tile
var _ground: Array = []  # [Rect2 in tiles, Color]
var _shapes: Array = []  # [kind, PackedVector2Array in tiles]
var _people: Array = []  # [Vector2 in tiles, name]
var _names: Array = []  # [Vector2 in tiles, text]
var _fronts: Array = []  # [Vector2 in tiles, direction in tiles]
var _warnings: Array = []  # [Vector2 in tiles, what is wrong]
var _letters := {}  # Vector2i tile -> its ground letter
var _fronted: Array = []  # [key, index into _shapes, Vector2 middle, Vector2 front]
var _footprints := {}  # object key -> [kind, Rect2 of the model on x and z] or []

func _init() -> void:
	set_anchors_preset(Control.PRESET_FULL_RECT)
	mouse_filter = Control.MOUSE_FILTER_STOP
	visible = false
	clip_contents = true

## Show the plan of `level` around tile `centre`, with `span` tiles across the screen.
func open(library: RefCounted, centre: Vector2, level: int, span := 120.0) -> void:
	_library = library
	_level = level
	_centre = centre
	_read()
	visible = true
	_zoom = get_viewport_rect().size.x / span
	queue_redraw()

func close() -> void:
	visible = false

func _read() -> void:
	_ground.clear()
	_shapes.clear()
	_people.clear()
	_names.clear()
	_fronts.clear()
	_warnings.clear()
	_letters.clear()
	_fronted.clear()
	var middle := Vector2i((_centre / SQUARE).floor())
	for sx in range(middle.x - REACH, middle.x + REACH + 1):
		for sy in range(middle.y - REACH, middle.y + REACH + 1):
			var square: Dictionary = _library.square(Vector2i(sx, sy), _level)
			if square.is_empty():
				continue
			_read_ground(Vector2(sx, sy) * SQUARE, square.rows)
			for placed: Dictionary in square.objects:
				_read_object(placed)
			for npc: Dictionary in square.npcs:
				_people.append([Vector2(npc.x + 0.5, npc.y + 0.5), String(npc.key).trim_prefix("npc.").replace("_", " ")])
	_check()

## What a person would call misplaced: a front with a wall in its face, and a lamp post out in the open street. Each is
## marked on the plan and printed, so a screenshot run lists them too.
func _check() -> void:
	var solid := {}  # Vector2i of an 8 m cell -> indices into _shapes
	for i in _shapes.size():
		if _shapes[i][0] in ["building", "wall", "cargo"] and _shapes[i][2] not in UNNAMED:
			var bounds := Rect2(_shapes[i][1][0], Vector2.ZERO)
			for point: Vector2 in _shapes[i][1]:
				bounds = bounds.expand(point)
			for x in range(floori(bounds.position.x / 8.0), floori(bounds.end.x / 8.0) + 1):
				for y in range(floori(bounds.position.y / 8.0), floori(bounds.end.y / 8.0) + 1):
					solid.get_or_add(Vector2i(x, y), []).append(i)
	for thing: Array in _fronted:
		var key: String = thing[0]
		var at: Vector2 = thing[2]
		var front: Vector2 = thing[3]
		if _blocked_ahead(solid, thing[1], at, front):
			_warn(at, key, "faces a wall")
		if key.contains("lamp"):
			var tile := Vector2i(at.floor())
			var paved := true
			for step: Vector2i in [Vector2i.LEFT, Vector2i.RIGHT, Vector2i.UP, Vector2i.DOWN]:
				paved = paved and _letters.get(tile + step, "") in ["g", "c"]
			if paved and not _near_solid(solid, at):
				_warn(at, key, "in the middle of the street")

func _blocked_ahead(solid: Dictionary, own: int, at: Vector2, front: Vector2) -> bool:
	var far := 0.6
	while far <= CLEAR:
		var point := at + front * far
		for i: int in solid.get(Vector2i((point / 8.0).floor()), []):
			if i != own and Geometry2D.is_point_in_polygon(point, _shapes[i][1]):
				return true
		far += 0.3
	return false

func _near_solid(solid: Dictionary, at: Vector2) -> bool:
	for step: Vector2 in [Vector2.LEFT, Vector2.RIGHT, Vector2.UP, Vector2.DOWN]:
		var point := at + step
		for i: int in solid.get(Vector2i((point / 8.0).floor()), []):
			if Geometry2D.is_point_in_polygon(point, _shapes[i][1]):
				return true
	return false

func _warn(at: Vector2, key: String, what: String) -> void:
	_warnings.append([at, what])
	print("PLAN_WARN: %s at %d, %d %s" % [key.trim_prefix("object."), floori(at.x), floori(at.y), what])

func _read_ground(origin: Vector2, rows: PackedStringArray) -> void:
	for row in rows.size():
		var line := rows[row]
		var y := origin.y + SQUARE - 1 - row
		for column in line.length():
			_letters[Vector2i(int(origin.x) + column, int(y))] = line[column]
		var from := 0
		# One rectangle for each run of the same ground.
		for x in range(1, line.length() + 1):
			if x == line.length() or line[x] != line[from]:
				if GROUND.has(line[from]):
					_ground.append([Rect2(origin.x + from, y, x - from, 1), GROUND[line[from]]])
				from = x

func _read_object(placed: Dictionary) -> void:
	var key: String = placed.key
	if key in HIDDEN:
		return
	if not _footprints.has(key):
		_footprints[key] = _measure(key)
	var known: Array = _footprints[key]
	if known.is_empty():
		return
	var box: Rect2 = known[1]
	var standing: Transform3D = MapView.standing(placed, 0.0)
	var corners := PackedVector2Array()
	for corner: Vector2 in [box.position, Vector2(box.end.x, box.position.y), box.end, Vector2(box.position.x, box.end.y)]:
		var at := standing * Vector3(corner.x, 0.0, corner.y)
		corners.append(Vector2(at.x, -at.z))
	_shapes.append([known[0], corners, key])
	for word: String in HAS_FRONT:
		if key.contains(word):
			var z := standing.basis.z.normalized()
			var front := Vector2(z.x, -z.z)
			# A lamp's box is off to one side of its post, so its arrow starts at the post.
			var at: Vector2 = (corners[0] + corners[2]) / 2.0
			if key.contains("lamp"):
				at = Vector2(standing.origin.x, -standing.origin.z)
			var sides: Array = [front]
			for both: String in TWO_SIDED:
				if key.contains(both):
					sides.append(-front)
			for side: Vector2 in sides:
				_fronts.append([at, side])
				_fronted.append([key, _shapes.size() - 1, at, side])
			break
	if known[0] == "building" and box.get_area() > 12.0 and key not in UNNAMED:
		var words := key.trim_prefix("object.").trim_prefix("grey_").split("_")
		if words.size() > 1 and words[-1].length() == 1:
			words.remove_at(words.size() - 1)
		_names.append([(corners[0] + corners[2]) / 2.0, " ".join(words)])

func _measure(key: String) -> Array:
	var def: Dictionary = _library.object(key)
	if def.is_empty():
		return []
	var kind: String = BY_CATEGORY.get(def.category, "prop")
	for prefix: String in BY_KEY:
		if key.begins_with(prefix):
			kind = BY_KEY[prefix]
	var model: Node3D = Models.instance(def.model)
	var box := _extent(model, Transform3D.IDENTITY)
	model.free()
	if box.size == Vector3.ZERO:
		return []
	return [kind, Rect2(box.position.x, box.position.z, box.size.x, box.size.z)]

func _extent(node: Node3D, to_root: Transform3D) -> AABB:
	var box := AABB()
	if node is MeshInstance3D and (node as MeshInstance3D).mesh != null:
		box = to_root * (node as MeshInstance3D).get_aabb()
	for child: Node in node.get_children():
		if child is Node3D:
			var inner := _extent(child, to_root * (child as Node3D).transform)
			if inner.size != Vector3.ZERO:
				box = inner if box.size == Vector3.ZERO else box.merge(inner)
	return box

func _screen(tile: Vector2) -> Vector2:
	var from := tile - _centre
	return size / 2.0 + Vector2(from.x, -from.y) * _zoom

func _gui_input(event: InputEvent) -> void:
	if event is InputEventMouseButton and event.pressed:
		if event.button_index == MOUSE_BUTTON_WHEEL_UP:
			_zoom = minf(_zoom * 1.15, 60.0)
		elif event.button_index == MOUSE_BUTTON_WHEEL_DOWN:
			_zoom = maxf(_zoom / 1.15, 2.0)
		queue_redraw()
	elif event is InputEventMouseMotion and event.button_mask != 0:
		_centre += Vector2(-event.relative.x, event.relative.y) / _zoom
		queue_redraw()
	accept_event()

func _draw() -> void:
	draw_rect(Rect2(Vector2.ZERO, size), Color("15130f"))
	for patch: Array in _ground:
		var tiles: Rect2 = patch[0]
		var corner := _screen(Vector2(tiles.position.x, tiles.end.y))
		draw_rect(Rect2(corner, tiles.size * _zoom + Vector2.ONE), patch[1])
	for kind: String in KINDS:
		var color: Color = KINDS[kind][1]
		for shape: Array in _shapes:
			if shape[0] != kind:
				continue
			var points := PackedVector2Array()
			for point: Vector2 in shape[1]:
				points.append(_screen(point))
			var middle := (points[0] + points[2]) / 2.0
			if kind == "plant" or kind == "light":
				var radius := maxf(points[0].distance_to(points[2]) * (0.33 if kind == "plant" else 0.2), 2.5)
				if kind == "light":
					radius = minf(radius, _zoom * 0.6)
				draw_circle(middle, radius, Color(color, 0.45 if kind == "plant" else 0.9))
				continue
			# Something thinner than a pixel cannot be filled.
			if points[0].distance_to(points[1]) > 1.0 and points[1].distance_to(points[2]) > 1.0:
				draw_colored_polygon(points, Color(color, 0.38))
			points.append(points[0])
			draw_polyline(points, color, 2.0 if kind == "building" or kind == "cargo" else 1.2, true)
	for front: Array in _fronts:
		var from := _screen(front[0])
		var along: Vector2 = Vector2(front[1].x, -front[1].y)
		var tip := from + along * maxf(_zoom * 2.0, 16.0)
		var side := along.orthogonal() * 5.0
		draw_line(from, tip, FACING, 2.0, true)
		draw_colored_polygon(PackedVector2Array([tip + along * 8.0, tip + side, tip - side]), FACING)
	var font := get_theme_default_font()
	for person: Array in _people:
		var at := _screen(person[0])
		draw_circle(at, maxf(_zoom * 0.3, 3.0), NPC)
		if _zoom >= 7.0:
			draw_string(font, at + Vector2(6, 4), person[1], HORIZONTAL_ALIGNMENT_LEFT, -1, 11, Color(NPC, 0.85))
	for named: Array in _names:
		var text: String = named[1]
		var width := font.get_string_size(text, HORIZONTAL_ALIGNMENT_LEFT, -1, 14).x
		var at: Vector2 = _screen(named[0]) + Vector2(-width / 2.0, 5.0)
		draw_string_outline(font, at, text, HORIZONTAL_ALIGNMENT_LEFT, -1, 14, 5, Color.BLACK)
		draw_string(font, at, text, HORIZONTAL_ALIGNMENT_LEFT, -1, 14, Color.WHITE)
	for warning: Array in _warnings:
		var at := _screen(warning[0])
		draw_arc(at, maxf(_zoom * 1.3, 12.0), 0.0, TAU, 32, WARN, 2.5, true)
		var where := at + Vector2(0.0, maxf(_zoom * 1.3, 12.0) + 14.0)
		draw_string_outline(font, where, warning[1], HORIZONTAL_ALIGNMENT_LEFT, -1, 12, 5, Color.BLACK)
		draw_string(font, where, warning[1], HORIZONTAL_ALIGNMENT_LEFT, -1, 12, WARN)
	_draw_grid(font)
	_draw_legend(font)

## A faint line every ten tiles, numbered, so a spot can be talked about.
func _draw_grid(font: Font) -> void:
	var half := size / 2.0 / _zoom
	var faint := Color(1, 1, 1, 0.09)
	var ink := Color(1, 1, 1, 0.55)
	for x in range(floori((_centre.x - half.x) / 10.0) * 10, ceili(_centre.x + half.x), 10):
		var sx := _screen(Vector2(x, 0)).x
		draw_line(Vector2(sx, 0), Vector2(sx, size.y), faint)
		draw_string(font, Vector2(sx + 3, size.y - 6), str(x), HORIZONTAL_ALIGNMENT_LEFT, -1, 11, ink)
	for y in range(floori((_centre.y - half.y) / 10.0) * 10, ceili(_centre.y + half.y), 10):
		var sy := _screen(Vector2(0, y)).y
		draw_line(Vector2(0, sy), Vector2(size.x, sy), faint)
		draw_string(font, Vector2(size.x - 26, sy - 3), str(y), HORIZONTAL_ALIGNMENT_LEFT, -1, 11, ink)

func _draw_legend(font: Font) -> void:
	var rows: Array = KINDS.values() + [["People", NPC], ["Which way it faces", FACING], ["Looks wrong", WARN], ["Water", GROUND.w]]
	var line := 19.0
	var corner := Vector2(12, 12)
	draw_rect(Rect2(corner, Vector2(226, rows.size() * line + 12)), Color(0, 0, 0, 0.72))
	for i in rows.size():
		var at := corner + Vector2(10, 10 + i * line)
		draw_rect(Rect2(at, Vector2(13, 13)), rows[i][1])
		draw_string(font, at + Vector2(22, 11), rows[i][0], HORIZONTAL_ALIGNMENT_LEFT, -1, 13, Color.WHITE)
