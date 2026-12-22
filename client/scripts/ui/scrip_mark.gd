extends Control
## The small mark that stands for Scrip beside a price, until there is art for it.

const UiTheme := preload("res://scripts/ui/ui_theme.gd")

func _init() -> void:
	custom_minimum_size = Vector2(11.0, 13.0)
	size_flags_vertical = Control.SIZE_SHRINK_CENTER
	mouse_filter = Control.MOUSE_FILTER_IGNORE

func _draw() -> void:
	var middle := size / 2.0
	var ink := UiTheme.ink("price_mark")
	draw_polyline([middle + Vector2(0.0, -5.5), middle + Vector2(5.0, 0.0), middle + Vector2(0.0, 5.5),
		middle + Vector2(-5.0, 0.0), middle + Vector2(0.0, -5.5)], ink, 1.5, true)
	draw_line(middle + Vector2(-2.0, 0.0), middle + Vector2(2.0, 0.0), ink, 1.5)
