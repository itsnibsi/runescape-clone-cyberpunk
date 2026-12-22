extends "res://scripts/ui/board.gd"
## The world map, opened from the minimap: the same painted squares as the minimap, north up, with the places named,
## where you are and where the quest wants you. Drag to move it, scroll to zoom.

const Painter := preload("res://scripts/minimap_painter.gd")

const SIZE := Vector2(980, 540)
## What is written on the map, and the tile it is written over.
const PLACES := [
	["Brakeman's Cross", Vector2(34, 58)], ["Market", Vector2(150, 58)], ["Cokeworks", Vector2(282, 80)],
	["The highway", Vector2(350, 70)], ["Pleasant Acres", Vector2(475, 76)],
	["The City", Vector2(1000, 60)],
]
## The squares that are looked at, west to east and south to north.
const FIRST := Vector2i(-1, -4)
const LAST := Vector2i(19, 5)
const MIN_SCALE := 1.2
const MAX_SCALE := 8.0
const ZOOM_STEP := 1.2

## A loaded `ContentLibrary`; without one the map stays dark.
var library: RefCounted

var _sheet := Control.new()
var _pictures := {}  # square -> Texture2D
var _unpainted: Array[Vector2i] = []
var _scale := 1.5  # pixels per tile
var _middle := Vector2(240, 32)  # the point at the middle of the sheet, in tiles (x east, y north)
var _here := Vector2.ZERO
var _goal: Variant = null

func _init() -> void:
	super("Map", SIZE)
	_sheet.clip_contents = true
	_sheet.size_flags_vertical = Control.SIZE_EXPAND_FILL
	_sheet.mouse_filter = Control.MOUSE_FILTER_STOP
	_sheet.mouse_default_cursor_shape = Control.CURSOR_MOVE
	_sheet.draw.connect(_paint)
	_sheet.gui_input.connect(_on_input)
	body.add_child(_sheet)
	repaint()

## What stands in the world has changed: paint every square again, over the old picture until it is done.
func repaint() -> void:
	_unpainted.clear()
	for x in range(FIRST.x, LAST.x + 1):
		for y in range(FIRST.y, LAST.y + 1):
			_unpainted.append(Vector2i(x, y))

## Open it showing the whole world, with you at `here` (a point in tiles), or close it.
func toggle_at(here: Vector2) -> void:
	if visible:
		close()
		return
	_here = here
	var squares := Vector2(LAST - FIRST + Vector2i.ONE) * Painter.SQUARE
	_middle = Vector2(FIRST) * Painter.SQUARE + squares / 2.0
	_scale = maxf((SIZE.x - UiTheme.PAD * 2.0) / squares.x, MIN_SCALE)
	open()

## Where we are and where the quest wants us (a point, or null), in tiles.
func show_state(here: Vector2, goal: Variant) -> void:
	_here = here
	_goal = goal
	if visible:
		_sheet.queue_redraw()

## A point in tiles, on a sheet of `box`.
static func on_sheet(point: Vector2, middle: Vector2, scale_by: float, box: Vector2) -> Vector2:
	var off := (point - middle) * scale_by
	return box / 2.0 + Vector2(off.x, -off.y)

func _process(_delta: float) -> void:
	# One square a frame: painting them all at once would be felt.
	if not visible or library == null or _unpainted.is_empty():
		return
	var square: Vector2i = _unpainted.pop_front()
	var data: Dictionary = library.square(square, 0)
	if not data.is_empty():
		_pictures[square] = ImageTexture.create_from_image(Painter.paint(square, data, library))
	_sheet.queue_redraw()

func _on_input(event: InputEvent) -> void:
	var motion := event as InputEventMouseMotion
	if motion != null and motion.button_mask & MOUSE_BUTTON_MASK_LEFT:
		_middle -= Vector2(motion.relative.x, -motion.relative.y) / _scale
		_sheet.queue_redraw()
	var click := event as InputEventMouseButton
	if click == null:
		return
	_sheet.accept_event()
	if click.pressed and click.button_index == MOUSE_BUTTON_WHEEL_UP:
		_scale = minf(_scale * ZOOM_STEP, MAX_SCALE)
		_sheet.queue_redraw()
	elif click.pressed and click.button_index == MOUSE_BUTTON_WHEEL_DOWN:
		_scale = maxf(_scale / ZOOM_STEP, MIN_SCALE)
		_sheet.queue_redraw()

func _paint() -> void:
	var box := _sheet.size
	_sheet.draw_rect(Rect2(Vector2.ZERO, box), Painter.VOID)
	for square: Vector2i in _pictures:
		var north_west := Vector2(square.x, square.y + 1) * Painter.SQUARE
		_sheet.draw_texture_rect(_pictures[square],
			Rect2(on_sheet(north_west, _middle, _scale, box), Vector2.ONE * Painter.SQUARE * _scale), false)
	var font := get_theme_default_font()
	for place: Array in PLACES:
		var at := on_sheet(place[1], _middle, _scale, box)
		var width := font.get_string_size(place[0], HORIZONTAL_ALIGNMENT_LEFT, -1, 15).x
		at.x -= width / 2.0
		_sheet.draw_string_outline(font, at, place[0], HORIZONTAL_ALIGNMENT_LEFT, -1, 15, 5, Color.BLACK)
		_sheet.draw_string(font, at, place[0], HORIZONTAL_ALIGNMENT_LEFT, -1, 15, UiTheme.TEXT)
	if _goal != null:
		var spot := on_sheet(_goal, _middle, _scale, box)
		var diamond := PackedVector2Array([spot + Vector2(0, -8), spot + Vector2(7, 0), spot + Vector2(0, 8), spot + Vector2(-7, 0)])
		_sheet.draw_colored_polygon(diamond, UiTheme.AMBER)
	var you := on_sheet(_here, _middle, _scale, box)
	_sheet.draw_circle(you, 6.0, Color.BLACK)
	_sheet.draw_circle(you, 4.5, Color.WHITE)
