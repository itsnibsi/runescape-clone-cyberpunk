extends ScrollContainer
## Empty slots of one size, as many across as the window fits, scrolling when they do not all show. Stands in for the
## inventory and the skills until step 10.

const SLOT := Color(0.0, 0.0, 0.0, 0.28)
const EDGE := Color(1.0, 1.0, 1.0, 0.055)
const GAP := 2.0

## Side of a slot with its gap, in pixels. It never changes with the window.
var cell: float

var _count: int
var _grid := Control.new()

func _init(count: int, slot: float) -> void:
	_count = count
	cell = slot
	horizontal_scroll_mode = ScrollContainer.SCROLL_MODE_DISABLED
	mouse_filter = Control.MOUSE_FILTER_PASS
	_grid.mouse_filter = Control.MOUSE_FILTER_IGNORE
	_grid.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	_grid.resized.connect(_flow, CONNECT_DEFERRED)
	_grid.draw.connect(_paint)
	add_child(_grid)

func columns() -> int:
	return clampi(int(_grid.size.x / cell), 1, _count)

func _flow() -> void:
	_grid.custom_minimum_size.y = ceili(float(_count) / columns()) * cell
	_grid.queue_redraw()

func _paint() -> void:
	var across := columns()
	var left := floorf(maxf(_grid.size.x - across * cell, 0.0) / 2.0)
	for i in _count:
		@warning_ignore("integer_division")
		var at := Vector2(left, 0.0) + Vector2(i % across, i / across) * cell
		var slot := Rect2(at, Vector2(cell, cell)).grow(-GAP)
		_grid.draw_rect(slot, SLOT)
		_grid.draw_rect(slot, EDGE, false, 1.0)
