extends ScrollContainer
## Empty slots of one size, as many across as the window fits, scrolling when they do not all show. The base of the item
## grids.

const SlotLook := preload("res://scripts/ui/ui_theme.gd")
const GAP := 2.0

## Side of a slot with its gap, in pixels. It never changes with the window.
var cell: float
## Slots start at the very left edge, in line with the text above them, instead of being centred.
var flush := false
## The theme style of a slot's box; its count is written in `<style>_count`.
var style := "slot"
## This many columns whatever the width; 0 for as many as fit.
var across := 0:
	set(value):
		across = value
		_flow()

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

## Show this many slots instead.
func set_slots(count: int) -> void:
	_count = count
	_flow()

func columns() -> int:
	if across > 0:
		return across
	return clampi(int((_grid.size.x + (GAP * 2.0 if flush else 0.0)) / cell), 1, _count)

## Where the first column starts: a slot's gap is outside the edge when flush.
func _left(across: int) -> float:
	return -GAP if flush else floorf(maxf(_grid.size.x - across * cell, 0.0) / 2.0)

func _flow() -> void:
	_grid.custom_minimum_size.y = ceili(float(_count) / columns()) * cell
	_grid.queue_redraw()

func _paint() -> void:
	var across := columns()
	var left := _left(across)
	for i in _count:
		@warning_ignore("integer_division")
		var at := Vector2(left, 0.0) + Vector2(i % across, i / across) * cell
		var slot := Rect2(at, Vector2(cell, cell)).grow(-GAP)
		_grid.draw_style_box(SlotLook.style_box(style), slot)
