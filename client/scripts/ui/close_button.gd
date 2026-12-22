extends Button
## The square button with a cross that shuts a panel.

const UiTheme := preload("res://scripts/ui/ui_theme.gd")
const SIDE := 26.0
const ARM := 4.5

func _init() -> void:
	focus_mode = Control.FOCUS_NONE
	custom_minimum_size = Vector2(SIDE, SIDE)
	size_flags_horizontal = Control.SIZE_SHRINK_CENTER
	size_flags_vertical = Control.SIZE_SHRINK_CENTER
	tooltip_text = "Close"

func _draw() -> void:
	var middle := size / 2.0
	var color := UiTheme.ink("close", "hover" if is_hovered() else "plain")
	for slant: float in [1.0, -1.0]:
		draw_line(middle + Vector2(-ARM, -ARM * slant), middle + Vector2(ARM, ARM * slant), color, 2.0, true)
