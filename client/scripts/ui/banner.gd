extends Control
## Good news worth stopping for, high in the middle of the screen: a level gained, a quest begun. One at a time, in
## the order they came, and it never takes the mouse.

const UiTheme := preload("res://scripts/ui/ui_theme.gd")

const TOP := 110.0
const SECONDS := 3.5
const FADE := 0.4

var _panel := PanelContainer.new()
var _title := Label.new()
var _line := Label.new()
var _waiting: Array = []  # [title, line]
var _left := 0.0
## Stay up and opaque (the gallery shows it so).
var held := false

func _init() -> void:
	theme = UiTheme.theme()
	set_anchors_preset(Control.PRESET_FULL_RECT)
	mouse_filter = Control.MOUSE_FILTER_IGNORE
	_panel.theme_type_variation = &"Notice"
	_panel.mouse_filter = Control.MOUSE_FILTER_IGNORE
	_panel.set_anchors_preset(Control.PRESET_CENTER_TOP)
	_panel.grow_horizontal = Control.GROW_DIRECTION_BOTH
	_panel.offset_top = TOP
	var rows := VBoxContainer.new()
	rows.mouse_filter = Control.MOUSE_FILTER_IGNORE
	_title.theme_type_variation = &"Title"
	_title.add_theme_color_override(&"font_color", UiTheme.AMBER)
	for label: Label in [_title, _line]:
		label.horizontal_alignment = HORIZONTAL_ALIGNMENT_CENTER
		label.mouse_filter = Control.MOUSE_FILTER_IGNORE
		rows.add_child(label)
	_panel.add_child(rows)
	_panel.visible = false
	add_child(_panel)

func announce(title: String, line := "") -> void:
	_waiting.append([title, line])
	if not _panel.visible:
		_next()

## What is up now, as "title|line", or "".
func text() -> String:
	return "%s|%s" % [_title.text, _line.text] if _panel.visible else ""

func _next() -> void:
	if _waiting.is_empty():
		_panel.visible = false
		return
	var news: Array = _waiting.pop_front()
	_title.text = news[0]
	_line.text = news[1]
	_line.visible = not _line.text.is_empty()
	_panel.reset_size()
	_panel.visible = true
	_left = SECONDS

func _process(delta: float) -> void:
	if not _panel.visible:
		return
	if held:
		_panel.modulate.a = 1.0
		return
	_left -= delta
	_panel.modulate.a = clampf(minf(_left, SECONDS - _left) / FADE, 0.0, 1.0)
	if _left <= 0.0:
		_next()

## A level-up message from the server as `[title, line]`, or an empty array for anything else.
static func level_up(message: String) -> Array:
	var head := message.get_slice(".", 0)
	if not head.begins_with("Your ") or not head.contains(" level is now "):
		return []
	var words := head.trim_prefix("Your ").split(" level is now ")
	return ["%s level %s" % [words[0], words[1]], message.substr(head.length() + 1).strip_edges()]
