extends Button
## A square button with one of the window pictures on it.

const UiTheme := preload("res://scripts/ui/ui_theme.gd")
const WindowIcons := preload("res://scripts/ui/window_icons.gd")
const SIDE := 26.0
const PICTURE := 16.0

var _icon: String

func _init(icon_name: String) -> void:
	_icon = icon_name
	focus_mode = Control.FOCUS_NONE
	custom_minimum_size = Vector2(SIDE, SIDE)
	size_flags_horizontal = Control.SIZE_SHRINK_CENTER
	size_flags_vertical = Control.SIZE_SHRINK_CENTER

func _draw() -> void:
	var tint := UiTheme.ink("close", "hover" if is_hovered() else "plain")
	WindowIcons.draw(self, _icon, ((size - Vector2(PICTURE, PICTURE)) / 2.0).floor(), PICTURE, tint)
