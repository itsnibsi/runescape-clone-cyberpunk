extends Control
## A window's content with a shade that can be drawn over it: a padlock, the window's name and that it is out of use for
## now. The content looks after refusing the clicks.

const UiTheme := preload("res://scripts/ui/ui_theme.gd")
const UNAVAILABLE := "Currently unavailable"

var _shade := Panel.new()
var _name := Label.new()

func _init(content: Control, window_name: String) -> void:
	mouse_filter = Control.MOUSE_FILTER_PASS
	add_child(content)
	content.set_anchors_and_offsets_preset(Control.PRESET_FULL_RECT)
	_shade.add_theme_stylebox_override(&"panel", UiTheme.style_box("shade"))
	_shade.mouse_filter = Control.MOUSE_FILTER_IGNORE
	_shade.visible = false
	add_child(_shade)
	_shade.set_anchors_and_offsets_preset(Control.PRESET_FULL_RECT)
	var rows := VBoxContainer.new()
	rows.alignment = BoxContainer.ALIGNMENT_CENTER
	rows.mouse_filter = Control.MOUSE_FILTER_IGNORE
	_shade.add_child(rows)
	rows.set_anchors_and_offsets_preset(Control.PRESET_FULL_RECT)
	var lock := Control.new()
	lock.custom_minimum_size = Vector2(0.0, 26.0)
	lock.mouse_filter = Control.MOUSE_FILTER_IGNORE
	lock.draw.connect(_draw_lock.bind(lock))
	rows.add_child(lock)
	_name.text = window_name
	var status := Label.new()
	status.text = UNAVAILABLE
	status.autowrap_mode = TextServer.AUTOWRAP_WORD_SMART
	status.add_theme_font_size_override(&"font_size", UiTheme.type_of("shade_status").size)
	status.add_theme_color_override(&"font_color", UiTheme.ink("shade_status"))
	for label: Label in [_name, status]:
		label.horizontal_alignment = HORIZONTAL_ALIGNMENT_CENTER
		rows.add_child(label)

func set_shut(shut: bool) -> void:
	_shade.visible = shut

## What the shade says, or "" while there is none.
func notice() -> String:
	return "%s\n%s" % [_name.text, UNAVAILABLE] if _shade.visible else ""

func _draw_lock(on: Control) -> void:
	var middle := Vector2(on.size.x / 2.0, on.size.y / 2.0)
	var steel := UiTheme.ink("shade_lock")
	on.draw_arc(middle + Vector2(0.0, -2.0), 6.0, PI, TAU, 16, steel, 2.5, true)
	for side: float in [-6.0, 6.0]:
		on.draw_line(middle + Vector2(side, -2.0), middle + Vector2(side, 1.0), steel, 2.5)
	on.draw_rect(Rect2(middle + Vector2(-9.0, 0.0), Vector2(18.0, 13.0)), steel)
	on.draw_rect(Rect2(middle + Vector2(-1.5, 4.0), Vector2(3.0, 5.0)), UiTheme.ink("shade_keyhole"))
