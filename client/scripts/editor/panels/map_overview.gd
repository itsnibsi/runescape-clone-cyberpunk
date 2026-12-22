extends Control
## The squares of one level from above. A click on one goes there; a drag over empty ones asks for new squares.

signal square_clicked(square: Vector2i)
signal region_dragged(squares: Rect2i)

const UiTheme := preload("res://scripts/ui/ui_theme.gd")

## `Array[Vector3i]`.
var squares: Array = []
var dirty: Array = []
var changed: Array = []
var level := 0
var current := Vector2i.MAX
var _from := Vector2i.MAX
var _to := Vector2i.MAX
var _bounds := Rect2i(0, 0, 1, 1)

func show_level(all: Array, at: int) -> void:
	squares = all
	level = at
	var low := Vector2i.ZERO
	var high := Vector2i.ZERO
	for square: Vector3i in squares:
		low = low.min(Vector2i(square.x, square.y))
		high = high.max(Vector2i(square.x, square.y))
	# A ring of empty cells around what there is, to drag new ones into.
	_bounds = Rect2i(low - Vector2i.ONE, high - low + Vector2i(3, 3))
	custom_minimum_size.y = clampf(_bounds.size.y * 12.0, 80.0, 180.0)
	queue_redraw()

func cell() -> float:
	return minf(size.x / _bounds.size.x, size.y / _bounds.size.y)

## The square under a point. North is up.
func at_point(point: Vector2) -> Vector2i:
	var origin := (size - Vector2(_bounds.size) * cell()) / 2.0
	var c := Vector2i(((point - origin) / cell()).floor())
	return Vector2i(_bounds.position.x + c.x, _bounds.end.y - 1 - c.y)

func rect_of(square: Vector2i) -> Rect2:
	var origin := (size - Vector2(_bounds.size) * cell()) / 2.0
	var c := Vector2(square.x - _bounds.position.x, _bounds.end.y - 1 - square.y)
	return Rect2(origin + c * cell(), Vector2.ONE * cell())

func _draw() -> void:
	draw_rect(Rect2(Vector2.ZERO, size), UiTheme.SCREEN)
	for square: Vector3i in squares:
		var here := Vector2i(square.x, square.y)
		if square.z == level:
			var color := UiTheme.STEEL.lightened(0.15)
			if changed.has(square):
				color = UiTheme.WORSE
			elif dirty.has(square):
				color = UiTheme.AMBER
			draw_rect(rect_of(here).grow(-1.0), color)
		elif square.z == level - 1:
			draw_rect(rect_of(here).grow(-2.0), UiTheme.STEEL, false, 1.0)  # the level below, as a ghost
	if current != Vector2i.MAX:
		draw_rect(rect_of(current), UiTheme.TEXT, false, 2.0)
	if _from != Vector2i.MAX:
		var box := rect_of(_from).merge(rect_of(_to))
		draw_rect(box, Color(UiTheme.AMBER, 0.25))
		draw_rect(box, UiTheme.AMBER, false, 1.0)

func _gui_input(event: InputEvent) -> void:
	var click := event as InputEventMouseButton
	var motion := event as InputEventMouseMotion
	if click != null and click.button_index == MOUSE_BUTTON_LEFT:
		var square := at_point(click.position)
		if click.pressed:
			if squares.has(Vector3i(square.x, square.y, level)):
				current = square
				square_clicked.emit(square)
			else:
				_from = square
				_to = square
		elif _from != Vector2i.MAX:
			var low := _from.min(_to)
			var made := Rect2i(low, _from.max(_to) - low + Vector2i.ONE)
			_from = Vector2i.MAX
			region_dragged.emit(made)
		queue_redraw()
	elif motion != null:
		var square := at_point(motion.position)
		tooltip_text = "square %d, %d%s" % [square.x, square.y, "" if squares.has(Vector3i(square.x, square.y, level)) else " (empty)"]
		if _from != Vector2i.MAX:
			_to = square
			queue_redraw()
