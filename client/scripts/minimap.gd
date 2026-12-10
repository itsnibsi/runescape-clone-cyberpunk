extends Control
## The minimap: a drawn map that turns with the camera and fills its window, with a round compass in its top-left
## corner and the run, health and adrenaline orbs down its right side. A bigger window shows more of the town. It only shows what it is told and
## reports clicks.

const MinimapMath := preload("res://scripts/minimap_math.gd")
const Painter := preload("res://scripts/minimap_painter.gd")
const UiTheme := preload("res://scripts/ui/ui_theme.gd")

signal walk_requested(tile: Vector2i)
signal north_requested
signal run_requested

const CORNER := 18.0  # radius of the compass and the orb
const INSET := 4.0
const MIN_SCALE := 3.0
const MAX_SCALE := 10.0
const ZOOM_STEP := 1.15
## How far inside the rim the arrow to a far goal sits.
const GOAL_EDGE := 12.0

const TICK := UiTheme.DIM
const RUST := Color(0.78, 0.42, 0.16)
const NEEDLE_NORTH := Color(0.68, 0.27, 0.20)
const NEEDLE_SOUTH := Color(0.48, 0.50, 0.50)
const SELF := Color.WHITE
const NPC := Color(1.0, 0.86, 0.20)
const PLAYER := Color(0.45, 0.85, 1.0)
const ITEM := Color(0.92, 0.18, 0.14)
const CACHE := Color(0.30, 0.92, 0.86)

## A loaded `ContentLibrary`; without one the map stays dark.
var library: RefCounted

var _scale := 5.0  # pixels per tile
var _here := Vector2.ZERO
var _yaw := 0.0
var _people: Array = []  # [point, is_npc]
var _flag: Variant = null  # point
var _heaps: Array = []  # points with items lying on them
var _goal: Variant = null  # point the quest wants you at
var _goal_text := ""
var _cache: Variant = null  # point of our recovery cache
var _energy := 100.0
var _running := false
var _pictures := {}  # Vector3i (sx, sy, plane) -> Texture2D, or null where there is no map
## The level drawn: the player's.
var plane := 0

var _map := Control.new()
var _compass := Round.new()
var _orb := Round.new()
var _life := Round.new()
var _rush := Round.new()
var _cell := Round.new()
var _charge := 100
var _adrenaline := 0
var _health := Vector2i(100, 100)

## A control that is only clickable inside its circle.
class Round extends Control:
	func _has_point(point: Vector2) -> bool:
		return point.distance_to(size / 2.0) <= size.x / 2.0

func _init() -> void:
	mouse_filter = Control.MOUSE_FILTER_IGNORE
	_map.clip_contents = true
	_add(_map, _draw_map, _map_input)
	for corner: Array in [[_compass, _draw_compass, north_requested], [_orb, _draw_orb, run_requested]]:
		var button: Control = corner[0]
		button.size = Vector2(CORNER, CORNER) * 2.0
		_add(button, corner[1], _button_input.bind(button, corner[2]))
	_life.size = Vector2(CORNER, CORNER) * 2.0
	_life.mouse_filter = Control.MOUSE_FILTER_PASS
	_life.draw.connect(_draw_life)
	add_child(_life)
	_life.tooltip_text = "Health 100 / 100"
	_rush.size = Vector2(CORNER, CORNER) * 2.0
	_rush.mouse_filter = Control.MOUSE_FILTER_PASS
	_rush.draw.connect(_draw_rush)
	add_child(_rush)
	_rush.tooltip_text = "Adrenaline 0%"
	# Implant charge, shown while something is fitted.
	_cell.size = Vector2(CORNER, CORNER) * 2.0
	_cell.mouse_filter = Control.MOUSE_FILTER_PASS
	_cell.draw.connect(_draw_charge)
	_cell.visible = false
	add_child(_cell)
	_orb.tooltip_text = "Run (R)"
	_compass.tooltip_text = "Face north"
	resized.connect(_arrange)

func _arrange() -> void:
	_map.size = size
	_compass.position = Vector2(INSET, INSET)
	_orb.position = Vector2(size.x - CORNER * 2.0 - INSET, INSET)
	_life.position = _orb.position + Vector2(0.0, CORNER * 2.0 + INSET)
	_rush.position = _life.position + Vector2(0.0, CORNER * 2.0 + INSET)
	# Under the compass: the right side is full at the smallest size.
	_cell.position = _compass.position + Vector2(0.0, CORNER * 2.0 + INSET)
	_map.queue_redraw()

## `PASS` with accepted clicks: buttons stop here, while a camera drag crossing the map carries on.
func _add(child: Control, painter: Callable, input: Callable) -> void:
	child.mouse_filter = Control.MOUSE_FILTER_PASS
	child.draw.connect(painter)
	child.gui_input.connect(input)
	add_child(child)

# ---- what the world tells us ----

## `here` and the others are points (see `minimap_math.gd`); `people` holds `[point, is_npc]`, `heaps` points.
func show_state(here: Vector2, yaw: float, people: Array, flag: Variant, heaps: Array) -> void:
	_heaps = heaps
	_here = here
	_yaw = yaw
	_people = people
	_flag = flag
	_map.queue_redraw()
	_compass.queue_redraw()

## The quest's next place (a point, or null) and what to do there. Drawn at the next `show_state`.
func show_objective(point: Variant, text: String) -> void:
	_goal = point
	_goal_text = text

## Our recovery cache (a point, or null). Drawn at the next `show_state`.
func show_cache(point: Variant) -> void:
	_cache = point

func cache_point() -> Variant:
	return _cache

func objective_text() -> String:
	return _goal_text

func heaps() -> Array:
	return _heaps

func show_run(percent: float, on: bool) -> void:
	if percent != _energy or on != _running:
		_energy = percent
		_running = on
		_orb.queue_redraw()

## Health, always on screen: a red orb under the run orb that fills as health does.
func show_health(current: int, maximum: int) -> void:
	if Vector2i(current, maximum) != _health:
		_health = Vector2i(current, maximum)
		_life.tooltip_text = "Health %d / %d" % [current, maximum]
		_life.queue_redraw()

func health_text() -> String:
	return str(_health.x)

## Adrenaline, under the health orb: an amber ring that closes as it builds.
func show_adrenaline(percent: int) -> void:
	if percent != _adrenaline:
		_adrenaline = percent
		_rush.tooltip_text = "Adrenaline %d%%" % percent
		_rush.queue_redraw()

func adrenaline_text() -> String:
	return str(_adrenaline)

## Implant charge, under the compass: a teal ring that opens as it is spent.
func show_charge(percent: int, fitted: bool) -> void:
	_charge = percent
	_cell.visible = fitted
	_cell.tooltip_text = "Implant charge %d%%" % percent
	_cell.queue_redraw()

## What the charge orb reads, or "" while it is hidden.
func charge_text() -> String:
	return str(_charge) if _cell.visible else ""

func _draw_charge() -> void:
	var centre := _dial(_cell)
	if _charge > 0:
		_cell.draw_arc(centre, CORNER - 4.0, -PI / 2.0, -PI / 2.0 + TAU * _charge / 100.0, 40, UiTheme.CHARGE, 2.0, true)
	_letter(_cell, centre, str(_charge), 13, UiTheme.TEXT)

func _draw_rush() -> void:
	var centre := _dial(_rush)
	if _adrenaline > 0:
		_rush.draw_arc(centre, CORNER - 4.0, -PI / 2.0, -PI / 2.0 + TAU * _adrenaline / 100.0, 40,
			Color(0.78, 0.55, 0.20), 2.0, true)
	_letter(_rush, centre, adrenaline_text(), 13, UiTheme.TEXT)

func _draw_life() -> void:
	var centre := _dial(_life)
	var share := clampf(float(_health.x) / float(maxi(_health.y, 1)), 0.0, 1.0)
	var low := share < 0.3
	var color := Color(0.80, 0.22, 0.18) if low else Color(0.62, 0.30, 0.26)
	# The fill rises from the bottom of the dial, like a flask.
	var radius := CORNER - 4.0
	var top := centre.y + radius - 2.0 * radius * share
	var points := PackedVector2Array()
	for step in 25:
		var a := PI * step / 24.0
		var y := centre.y + cos(a) * radius
		if y >= top:
			points.append(Vector2(centre.x - sin(a) * radius, y))
	for step in 25:
		var a := PI * (24 - step) / 24.0
		var y := centre.y + cos(a) * radius
		if y >= top:
			points.append(Vector2(centre.x + sin(a) * radius, y))
	if points.size() > 2:
		_life.draw_colored_polygon(points, color)
	_letter(_life, centre, health_text(), 13, UiTheme.TEXT)

## The number on the run orb: whole percent of energy.
func orb_text() -> String:
	return str(floori(_energy))

func map_rect() -> Rect2:
	return _map.get_global_rect()

func compass_rect() -> Rect2:
	return _compass.get_global_rect()

func orb_rect() -> Rect2:
	return _orb.get_global_rect()

func pixels_per_tile() -> float:
	return _scale

# ---- input ----

func _map_input(event: InputEvent) -> void:
	if not event is InputEventMouseButton:
		return
	_map.accept_event()
	if not event.pressed:
		return
	match event.button_index:
		MOUSE_BUTTON_LEFT:
			var point := MinimapMath.to_point(event.position, _here, _yaw, _scale, _map.size)
			walk_requested.emit(Vector2i(point.floor()))
		MOUSE_BUTTON_WHEEL_UP:
			_scale = minf(_scale * ZOOM_STEP, MAX_SCALE)
			_map.queue_redraw()
		MOUSE_BUTTON_WHEEL_DOWN:
			_scale = maxf(_scale / ZOOM_STEP, MIN_SCALE)
			_map.queue_redraw()

func _button_input(event: InputEvent, button: Control, pressed_signal: Signal) -> void:
	if not event is InputEventMouseButton:
		return
	button.accept_event()
	if event.pressed and event.button_index == MOUSE_BUTTON_LEFT:
		pressed_signal.emit()

# ---- drawing ----

func _draw_map() -> void:
	_map.draw_rect(Rect2(Vector2.ZERO, _map.size), Painter.VOID)
	# In picture space `y` runs south, so a square's north edge is its smallest `y`.
	_map.draw_set_transform(_map.size / 2.0, _yaw, Vector2(_scale, _scale))
	# As many squares as the window's corners reach, however it is turned.
	var reach := Vector2.ONE * (_map.size.length() / 2.0 / _scale)
	var first := Vector2i(((_here - reach) / Painter.SQUARE).floor())
	var last := Vector2i(((_here + reach) / Painter.SQUARE).floor())
	for x in range(first.x, last.x + 1):
		for y in range(first.y, last.y + 1):
			var square := Vector2i(x, y)
			var picture := _picture(square)
			if picture != null:
				var corner := Vector2(square.x, -(square.y + 1)) * Painter.SQUARE - Vector2(_here.x, -_here.y)
				_map.draw_texture_rect(picture, Rect2(corner, Vector2.ONE * Painter.SQUARE), false)
	_map.draw_set_transform(Vector2.ZERO)
	for heap: Vector2 in _heaps:  # under the people
		_dot(_on_map(heap), ITEM)
	for person: Array in _people:
		_dot(_on_map(person[0]), NPC if person[1] else PLAYER)
	if _flag != null:
		var foot := _on_map(_flag)
		_map.draw_line(foot, foot + Vector2(0.0, -11.0), Color.BLACK, 3.0)
		_map.draw_line(foot, foot + Vector2(0.0, -11.0), SELF, 1.0)
		_map.draw_colored_polygon([foot + Vector2(0.5, -11.0), foot + Vector2(8.0, -8.5), foot + Vector2(0.5, -6.0)], RUST)
	_dot(_map.size / 2.0, SELF)
	if _cache != null:
		_draw_cache()
	if _goal != null:
		_draw_goal()

## A diamond on the place, or, when it is off the map, an arrow on the rim towards it; the words along the bottom.
func _draw_goal() -> void:
	var centre := _map.size / 2.0
	var away := _on_map(_goal) - centre
	var room := centre - Vector2(GOAL_EDGE, GOAL_EDGE)
	var fit := minf(room.x / maxf(absf(away.x), 0.001), room.y / maxf(absf(away.y), 0.001))
	if fit >= 1.0:
		var at := centre + away
		_map.draw_colored_polygon([at + Vector2(0, -7), at + Vector2(5, 0), at + Vector2(0, 7), at + Vector2(-5, 0)], UiTheme.AMBER)
		_map.draw_polyline([at + Vector2(0, -7), at + Vector2(5, 0), at + Vector2(0, 7), at + Vector2(-5, 0), at + Vector2(0, -7)], Color.BLACK, 1.0, true)
	else:
		var at := centre + away * fit
		var ahead := away.normalized()
		var side := ahead.orthogonal() * 6.0
		_map.draw_colored_polygon([at + ahead * 9.0, at - ahead * 3.0 + side, at - ahead * 3.0 - side], UiTheme.AMBER)
	var font := get_theme_default_font()
	var width := _map.size.x - 12.0
	var tall := font.get_multiline_string_size(_goal_text, HORIZONTAL_ALIGNMENT_CENTER, width, UiTheme.FONT_SMALL).y
	var from := Vector2(6.0, _map.size.y - tall - 4.0 + font.get_ascent(UiTheme.FONT_SMALL))
	_map.draw_multiline_string_outline(font, from, _goal_text, HORIZONTAL_ALIGNMENT_CENTER, width, UiTheme.FONT_SMALL, -1, 4, Color.BLACK)
	_map.draw_multiline_string(font, from, _goal_text, HORIZONTAL_ALIGNMENT_CENTER, width, UiTheme.FONT_SMALL, -1, UiTheme.AMBER)

## A square on the cache, kept on the rim while it is off the map.
func _draw_cache() -> void:
	var centre := _map.size / 2.0
	var away := _on_map(_cache) - centre
	var room := centre - Vector2(GOAL_EDGE, GOAL_EDGE)
	var fit := minf(room.x / maxf(absf(away.x), 0.001), room.y / maxf(absf(away.y), 0.001))
	var square := Rect2(centre + away * minf(fit, 1.0) - Vector2(4.0, 4.0), Vector2(8.0, 8.0))
	_map.draw_rect(square.grow(1.5), Color.BLACK)
	_map.draw_rect(square, CACHE)

func _on_map(point: Vector2) -> Vector2:
	return MinimapMath.to_screen(point, _here, _yaw, _scale, _map.size)

func _dot(at: Vector2, color: Color) -> void:
	_map.draw_circle(at, 2.5, color, true, -1.0, true)

func _picture(square: Vector2i) -> Texture2D:
	if library == null:
		return null
	var key := Vector3i(square.x, square.y, plane)
	if not _pictures.has(key):
		var data: Dictionary = library.square(square, plane)
		_pictures[key] = null if data.is_empty() else ImageTexture.create_from_image(Painter.paint(square, data, library))
	return _pictures[key]

## Made of the same stuff as the window frames: a dark outline, a thin steel ring and the see-through face.
func _dial(on: Control) -> Vector2:
	var centre := on.size / 2.0
	on.draw_circle(centre, CORNER, UiTheme.OUTLINE, true, -1.0, true)
	on.draw_circle(centre, CORNER - 1.0, UiTheme.STEEL, true, -1.0, true)
	on.draw_arc(centre, CORNER - 1.5, PI * 0.75, PI * 1.75, 24, Color(1.0, 1.0, 1.0, 0.16), 1.0, true)
	on.draw_circle(centre, CORNER - 3.0, UiTheme.FACE, true, -1.0, true)
	return centre

func _draw_compass() -> void:
	var centre := _dial(_compass)
	# Marks for east, south and west turn with the needle; its red end is north.
	var north := Vector2.UP.rotated(_yaw)
	var side := north.orthogonal() * 3.0
	for quarter in range(1, 4):
		var mark := north.rotated(quarter * PI / 2.0)
		_compass.draw_line(centre + mark * (CORNER - 6.5), centre + mark * (CORNER - 4.5), TICK, 1.0, true)
	var reach := north * (CORNER - 4.5)
	_compass.draw_colored_polygon([centre + side, centre + reach, centre - side], NEEDLE_NORTH)
	_compass.draw_colored_polygon([centre - side, centre - reach, centre + side], NEEDLE_SOUTH)
	_compass.draw_circle(centre, 2.0, UiTheme.OUTLINE)

func _draw_orb() -> void:
	var centre := _dial(_orb)
	# An arc that empties with the energy; amber while running is on.
	var color := UiTheme.AMBER if _running else TICK
	if _energy > 0.0:
		_orb.draw_arc(centre, CORNER - 4.0, -PI / 2.0, -PI / 2.0 + TAU * _energy / 100.0, 40, color, 2.0, true)
	_runner(centre, Color(UiTheme.AMBER, 0.35) if _running else Color(SELF, 0.16))
	_letter(_orb, centre, orb_text(), 13, UiTheme.AMBER if _running else UiTheme.TEXT)

## A figure in mid-stride, drawn faint behind the number. Points are pixels from the orb's centre.
func _runner(centre: Vector2, color: Color) -> void:
	_orb.draw_set_transform(centre * 0.35, 0.0, Vector2(0.65, 0.65))  # shrunk about the centre
	_orb.draw_circle(centre + Vector2(4.0, -11.0), 3.0, color)
	for limb: Array in [
		[Vector2(2.0, -7.0), Vector2(-2.0, 2.0)],  # body
		[Vector2(-8.0, -3.0), Vector2(-4.0, -7.0), Vector2(1.0, -6.0), Vector2(5.0, -1.0), Vector2(10.0, -2.0)],  # arms
		[Vector2(-2.0, 2.0), Vector2(4.0, 6.0), Vector2(2.0, 13.0)],  # front leg
		[Vector2(-2.0, 2.0), Vector2(-5.0, 8.0), Vector2(-12.0, 9.0)],  # back leg
	]:
		var points := PackedVector2Array()
		for point: Vector2 in limb:
			points.append(centre + point)
		_orb.draw_polyline(points, color, 3.0, true)
	_orb.draw_set_transform(Vector2.ZERO)

func _letter(on: Control, centre: Vector2, text: String, font_size: int, color: Color) -> void:
	var font := get_theme_default_font()
	var extent := font.get_string_size(text, HORIZONTAL_ALIGNMENT_LEFT, -1, font_size)
	var at := centre + Vector2(-extent.x / 2.0, font.get_ascent(font_size) - extent.y / 2.0)
	on.draw_string_outline(font, at, text, HORIZONTAL_ALIGNMENT_LEFT, -1, font_size, 3, Color.BLACK)
	on.draw_string(font, at, text, HORIZONTAL_ALIGNMENT_LEFT, -1, font_size, color)
