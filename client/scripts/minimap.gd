extends Control
## The minimap in the top-right corner: a drawn square map that turns with the camera, a round compass on its top-left
## corner and the run orb on its top-right. It only shows what it is told and reports clicks. A plain frame until the
## window manager (step 9).

const MinimapMath := preload("res://scripts/minimap_math.gd")
const Painter := preload("res://scripts/minimap_painter.gd")

signal walk_requested(tile: Vector2i)
signal north_requested
signal run_requested

const MAP := 200.0
const CORNER := 22.0  # radius of the compass and the orb
const MARGIN := 6.0
const MIN_SCALE := 3.0
const MAX_SCALE := 10.0
const ZOOM_STEP := 1.15

const FRAME := Color(0.17, 0.15, 0.13)
const RIM := Color(0.46, 0.38, 0.28)
const AMBER := Color(1.0, 0.76, 0.34)
const RUST := Color(0.78, 0.42, 0.16)
const NEEDLE_NORTH := Color(0.80, 0.20, 0.14)
const NEEDLE_SOUTH := Color(0.62, 0.62, 0.60)
const SELF := Color.WHITE
const NPC := Color(1.0, 0.86, 0.20)
const PLAYER := Color(0.45, 0.85, 1.0)

## A loaded `ContentLibrary`; without one the map stays dark.
var library: RefCounted

var _scale := 5.0  # pixels per tile
var _here := Vector2.ZERO
var _yaw := 0.0
var _people: Array = []  # [point, is_npc]
var _flag: Variant = null  # point
var _energy := 100.0
var _running := false
var _pictures := {}  # Vector2i square -> Texture2D, or null where there is no map

var _map := Control.new()
var _compass := Round.new()
var _orb := Round.new()

## A control that is only clickable inside its circle.
class Round extends Control:
	func _has_point(point: Vector2) -> bool:
		return point.distance_to(size / 2.0) <= size.x / 2.0

func _init() -> void:
	var whole := MAP + CORNER * 2.0
	set_anchors_preset(Control.PRESET_TOP_RIGHT)
	offset_left = -whole - MARGIN
	offset_right = -MARGIN
	offset_top = MARGIN
	offset_bottom = MARGIN + whole
	mouse_filter = Control.MOUSE_FILTER_IGNORE
	_map.position = Vector2(CORNER, CORNER)
	_map.size = Vector2(MAP, MAP)
	_map.clip_contents = true
	_add(_map, _draw_map, _map_input)
	for corner: Array in [[_compass, 0.0, _draw_compass, north_requested], [_orb, MAP, _draw_orb, run_requested]]:
		var button: Control = corner[0]
		button.position = Vector2(corner[1], 0.0)
		button.size = Vector2(CORNER, CORNER) * 2.0
		_add(button, corner[2], _button_input.bind(button, corner[3]))
	_orb.tooltip_text = "Run (R)"
	_compass.tooltip_text = "Face north"

## `PASS` with accepted clicks: buttons stop here, while a camera drag crossing the map carries on.
func _add(child: Control, painter: Callable, input: Callable) -> void:
	child.mouse_filter = Control.MOUSE_FILTER_PASS
	child.draw.connect(painter)
	child.gui_input.connect(input)
	add_child(child)

# ---- what the world tells us ----

## `here` and the others are points (see `minimap_math.gd`); `people` holds `[point, is_npc]`.
func show_state(here: Vector2, yaw: float, people: Array, flag: Variant) -> void:
	_here = here
	_yaw = yaw
	_people = people
	_flag = flag
	_map.queue_redraw()
	_compass.queue_redraw()

func show_run(percent: float, on: bool) -> void:
	if percent != _energy or on != _running:
		_energy = percent
		_running = on
		_orb.queue_redraw()

func covers(point: Vector2) -> bool:
	if map_rect().has_point(point):
		return true
	return [_compass, _orb].any(func(c: Control) -> bool: return c.get_global_rect().get_center().distance_to(point) <= CORNER)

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

func _draw() -> void:
	var frame := Rect2(_map.position, _map.size)
	draw_rect(frame.grow(4.0), FRAME)
	draw_rect(frame.grow(4.0), RIM, false, 1.0)

func _draw_map() -> void:
	_map.draw_rect(Rect2(Vector2.ZERO, _map.size), Painter.VOID)
	var middle := Vector2i((_here / Painter.SQUARE).floor())
	# In picture space `y` runs south, so a square's north edge is its smallest `y`.
	_map.draw_set_transform(_map.size / 2.0, _yaw, Vector2(_scale, _scale))
	for dx in range(-1, 2):
		for dy in range(-1, 2):
			var square := middle + Vector2i(dx, dy)
			var picture := _picture(square)
			if picture != null:
				var corner := Vector2(square.x, -(square.y + 1)) * Painter.SQUARE - Vector2(_here.x, -_here.y)
				_map.draw_texture_rect(picture, Rect2(corner, Vector2.ONE * Painter.SQUARE), false)
	_map.draw_set_transform(Vector2.ZERO)
	for person: Array in _people:
		_dot(_on_map(person[0]), NPC if person[1] else PLAYER)
	if _flag != null:
		var foot := _on_map(_flag)
		_map.draw_line(foot, foot + Vector2(0.0, -11.0), Color.BLACK, 3.0)
		_map.draw_line(foot, foot + Vector2(0.0, -11.0), SELF, 1.0)
		_map.draw_colored_polygon([foot + Vector2(0.5, -11.0), foot + Vector2(8.0, -8.5), foot + Vector2(0.5, -6.0)], RUST)
	_dot(_map.size / 2.0, SELF)

func _on_map(point: Vector2) -> Vector2:
	return MinimapMath.to_screen(point, _here, _yaw, _scale, _map.size)

func _dot(at: Vector2, color: Color) -> void:
	_map.draw_circle(at, 3.5, Color.BLACK)
	_map.draw_circle(at, 2.5, color)

func _picture(square: Vector2i) -> Texture2D:
	if library == null:
		return null
	if not _pictures.has(square):
		var data: Dictionary = library.square(square)
		_pictures[square] = null if data.is_empty() else ImageTexture.create_from_image(Painter.paint(square, data, library))
	return _pictures[square]

func _draw_compass() -> void:
	var centre := _compass.size / 2.0
	_compass.draw_circle(centre, CORNER, FRAME)
	_compass.draw_arc(centre, CORNER - 1.0, 0.0, TAU, 40, RIM, 2.0, true)
	# Marks for east, south and west turn with the needle; its red end is north.
	var north := Vector2.UP.rotated(_yaw)
	var side := north.orthogonal() * 5.0
	for quarter in range(1, 4):
		var mark := north.rotated(quarter * PI / 2.0)
		_compass.draw_line(centre + mark * (CORNER - 7.0), centre + mark * (CORNER - 3.0), RIM, 2.0, true)
	var reach := north * (CORNER - 4.0)
	_compass.draw_colored_polygon([centre + side, centre + reach, centre - side], NEEDLE_NORTH)
	_compass.draw_colored_polygon([centre - side, centre - reach, centre + side], NEEDLE_SOUTH)
	_compass.draw_circle(centre, 2.5, FRAME)

func _draw_orb() -> void:
	var centre := _orb.size / 2.0
	_orb.draw_circle(centre, CORNER, FRAME)
	# An arc that empties with the energy; amber while running is on.
	var color := AMBER if _running else RIM
	if _energy > 0.0:
		_orb.draw_arc(centre, CORNER - 4.0, -PI / 2.0, -PI / 2.0 + TAU * _energy / 100.0, 40, color, 4.0, true)
	_orb.draw_arc(centre, CORNER - 1.0, 0.0, TAU, 40, color, 2.0, true)
	_runner(centre, Color(AMBER, 0.6) if _running else Color(SELF, 0.38))
	_letter(_orb, centre, "%d%%" % floori(_energy), 11, AMBER if _running else SELF)

## A figure in mid-stride, drawn faint behind the percentage. Points are pixels from the orb's centre.
func _runner(centre: Vector2, color: Color) -> void:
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

func _letter(on: Control, centre: Vector2, text: String, font_size: int, color: Color) -> void:
	var font := get_theme_default_font()
	var extent := font.get_string_size(text, HORIZONTAL_ALIGNMENT_LEFT, -1, font_size)
	var at := centre + Vector2(-extent.x / 2.0, font.get_ascent(font_size) - extent.y / 2.0)
	on.draw_string_outline(font, at, text, HORIZONTAL_ALIGNMENT_LEFT, -1, font_size, 4, Color.BLACK)
	on.draw_string(font, at, text, HORIZONTAL_ALIGNMENT_LEFT, -1, font_size, color)
