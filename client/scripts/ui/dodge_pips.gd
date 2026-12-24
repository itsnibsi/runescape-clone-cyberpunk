extends Control
## The dodges left, as a row of small bars over the ability bar. Seen only while one is spent.

const UiTheme := preload("res://scripts/ui/ui_theme.gd")
const EACH := Vector2(22.0, 4.0)

var _left := -1
var _most := 0

func _init() -> void:
	mouse_filter = Control.MOUSE_FILTER_IGNORE
	visible = false

## `bar` is where the ability bar is.
func show_dodges(left: int, most: int, bar: Rect2) -> void:
	visible = left < most
	position = Vector2(bar.end.x - most * (EACH.x + UiTheme.TIGHT), bar.position.y - EACH.y - UiTheme.TIGHT).floor()
	if left == _left and most == _most:
		return
	_left = left
	_most = most
	queue_redraw()

func _draw() -> void:
	for i in _most:
		draw_rect(Rect2(Vector2(i * (EACH.x + UiTheme.TIGHT), 0.0), EACH), UiTheme.AMBER if i < _left else UiTheme.DIM)
