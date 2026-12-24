extends Control
## The dodges left, as a row of small bars over the ability bar, and before them a longer one that fills until we can
## parry again. Seen only while any is spent.

const UiTheme := preload("res://scripts/ui/ui_theme.gd")
const EACH := Vector2(22.0, 4.0)
const PARRY := Vector2(48.0, 4.0)

var _left := -1
var _most := 0
var _parry := 1.0

func _init() -> void:
	mouse_filter = Control.MOUSE_FILTER_IGNORE
	visible = false

## `bar` is where the ability bar is, and `parry` how much of the wait for the next parry is over.
func show_dodges(left: int, most: int, bar: Rect2, parry := 1.0) -> void:
	visible = left < most or parry < 1.0
	position = Vector2(bar.end.x - most * (EACH.x + UiTheme.TIGHT) - PARRY.x - UiTheme.GAP, bar.position.y - EACH.y - UiTheme.TIGHT).floor()
	if left == _left and most == _most and parry == _parry:
		return
	_left = left
	_most = most
	_parry = parry
	queue_redraw()

func _draw() -> void:
	draw_rect(Rect2(Vector2.ZERO, PARRY), UiTheme.DIM)
	draw_rect(Rect2(Vector2.ZERO, Vector2(PARRY.x * _parry, PARRY.y)), UiTheme.AMBER)
	for i in _most:
		draw_rect(Rect2(Vector2(PARRY.x + UiTheme.GAP + i * (EACH.x + UiTheme.TIGHT), 0.0), EACH), UiTheme.AMBER if i < _left else UiTheme.DIM)
