extends "res://scripts/editor/tools/tool.gd"
## Paint the ground: a brush, a rectangle (filled or outline, `Shift`+drag), a flood fill or a polygon.

const SURFACES := [["d", "Dirt"], ["g", "Gravel"], ["c", "Concrete"], ["a", "Asphalt"], ["p", "Paving"], ["m", "Grass"], ["w", "Water"], [".", "Nothing"]]
const PREVIEW := {"d": Color("8a6a48"), "g": Color("a09a90"), "c": Color("c4c0b8"), "a": Color("6a6c74"), "p": Color("9ea4ac"), "m": Color("7aa050"), "w": Color("4a90c0"), ".": Color("201c18")}

var surface := "c"
var shape := "brush"
var _from := Vector2i.ZERO
var _last := Vector2i.ZERO
var _down := false
var _rect := false
var _corners: Array = []  # the polygon being drawn
var _surfaces_row: Control
var _shape_row: Control

func _surface() -> String:
	return "." if mode.erasing() else surface

func press(event: InputEventMouseButton) -> void:
	_from = mode.cursor
	_last = mode.cursor
	_rect = event.shift_pressed or shape == "rect"
	if shape == "polygon":
		var corner := Vector2i(mode.point.round())
		if _corners.size() >= 3 and corner == _corners[0]:
			_fill_polygon()
		elif not _corners.has(corner):
			_corners.append(corner)
	elif shape == "fill" and not event.shift_pressed:
		state.apply(doc.fill_ground(mode.cursor, state.level, _surface()))
	else:
		_down = true
		if not _rect:
			doc.begin("Paint ground")
			_paint(Grid.brush(mode.cursor, mode.size))

func motion() -> void:
	if _down and not _rect and mode.cursor != _last:
		var tiles := {}
		for at: Vector2i in Grid.line(_last, mode.cursor):
			for tile: Vector2i in Grid.brush(at, mode.size):
				tiles[tile] = true
		_last = mode.cursor
		var list: Array[Vector2i] = []
		list.assign(tiles.keys())
		_paint(list)

func release() -> void:
	if not _down:
		return
	_down = false
	if _rect:
		state.apply(doc.paint_ground(Grid.area(_from, mode.cursor, mode.filled, mode.size), state.level, _surface()))
	else:
		doc.commit()
		mode.view.flush()

func _paint(tiles: Array[Vector2i]) -> void:
	state.apply(doc.paint_ground(tiles, state.level, _surface()))

func _fill_polygon() -> void:
	if _corners.size() >= 3:
		state.apply(doc.paint_ground(Grid.polygon(_corners, mode.filled, mode.size), state.level, _surface()))
	_corners.clear()

func set_surface(to: String) -> void:
	surface = to
	if _surfaces_row != null:
		Kit.choose(_surfaces_row, to)

func set_shape(to: String) -> void:
	shape = to
	_corners.clear()
	if _shape_row != null:
		Kit.choose(_shape_row, to)

func key(event: InputEventKey) -> bool:
	if event.keycode == KEY_G:
		set_shape("brush" if shape == "polygon" else "polygon")
		return true
	if shape == "polygon" and (event.keycode == KEY_ENTER or event.keycode == KEY_KP_ENTER):
		_fill_polygon()
		return true
	return false

func draw(g: Gizmos, _ghosts: Array) -> void:
	var color: Color = PREVIEW[_surface()]
	if shape == "polygon":
		var points := _corners.duplicate()
		if mode.cursor_ok:
			points.append(Vector2i(mode.point.round()))
		for i in points.size():
			g.pin(Vector2(points[i]), color, 0.15)
			if i > 0:
				g.ground_line(Vector2(points[i - 1]), Vector2(points[i]), Gizmos.CURSOR)
		if points.size() >= 3:
			g.ground_line(Vector2(points[-1]), Vector2(points[0]), Color(Gizmos.CURSOR, 0.4))
			for tile: Vector2i in Grid.polygon(points, mode.filled, mode.size).slice(0, 4000):
				g.fill_tile(tile, Color(color, 0.35))
			var around := Grid.bounds(points)
			readout(g, Rect2i(around.position, around.size - Vector2i.ONE))
		return
	if not mode.cursor_ok:
		return
	var tiles: Array = Grid.brush(mode.cursor, mode.size)
	if _down and _rect:
		tiles = Grid.area(_from, mode.cursor, mode.filled, mode.size)
		readout(g, Grid.rect_between(_from, mode.cursor))
	elif shape == "fill" or shape == "rect":
		tiles = [mode.cursor]
	g.region(tiles.slice(0, 4000), Gizmos.CURSOR, Color(color, 0.4))

func hint() -> String:
	match shape:
		"fill":
			return "Click: fill the connected ground.  Shift+drag: rectangle."
		"rect":
			return "Drag: rectangle (F: %s, [ ] width %d)." % ["filled" if mode.filled else "outline", mode.size]
		"polygon":
			return "Click corners; Enter or the first corner fills.  Esc: start over."
	return "Drag: paint (size %d, [ ]).  Shift+drag: rectangle.  G: polygon.  X: erase." % mode.size

func options() -> Control:
	var row := HBoxContainer.new()
	_surfaces_row = Kit.segment(SURFACES.map(func(s: Array) -> Array: return [s[0], s[1], "Paint " + String(s[1]).to_lower()]), surface, set_surface)
	row.add_child(_surfaces_row)
	row.add_child(VSeparator.new())
	_shape_row = Kit.segment([["brush", "Brush", "Paint freely"], ["rect", "Rectangle", "Drag a rectangle or line"],
		["fill", "Fill", "Flood the connected ground"], ["polygon", "Polygon (G)", "Click the corners"]], shape, set_shape)
	row.add_child(_shape_row)
	row.add_child(mode.filled_check())
	return row

func cancel() -> bool:
	if _down:
		_down = false
		if not _rect:
			state.apply(doc.cancel())
		return true
	if not _corners.is_empty():
		_corners.clear()
		return true
	return false
