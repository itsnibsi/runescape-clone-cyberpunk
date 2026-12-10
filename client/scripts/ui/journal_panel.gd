extends ScrollContainer
## The Journal window's list: every quest by name, coloured by where it stands. Pressing one opens it in the quest book.

const UiTheme := preload("res://scripts/ui/ui_theme.gd")

## Not started, under way, finished.
const COLORS := {"new": Color(0.9, 0.38, 0.32), "active": Color(0.93, 0.76, 0.3), "done": Color(0.45, 0.8, 0.42)}
const ABOUT := {"new": "Not started", "active": "Under way", "done": "Finished"}

## A quest was pressed.
signal picked(quest: String)

var _list := VBoxContainer.new()
var _entries: Array = []
var _buttons := {}  # quest name -> Button

func _init() -> void:
	theme = UiTheme.theme()
	theme_type_variation = &"Padded"
	horizontal_scroll_mode = ScrollContainer.SCROLL_MODE_DISABLED
	mouse_filter = Control.MOUSE_FILTER_PASS
	_list.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	_list.add_theme_constant_override("separation", UiTheme.TIGHT)
	add_child(_list)

## `entries` as `quest_guide.journal()` gives them.
func show_quests(entries: Array) -> void:
	if entries == _entries:
		return
	_entries = entries
	for child: Node in _list.get_children():
		_list.remove_child(child)
		child.queue_free()
	_buttons.clear()
	for entry: Dictionary in entries:
		var button := Button.new()
		button.text = entry.name
		button.alignment = HORIZONTAL_ALIGNMENT_LEFT
		button.text_overrun_behavior = TextServer.OVERRUN_TRIM_ELLIPSIS
		button.focus_mode = Control.FOCUS_NONE
		button.mouse_default_cursor_shape = Control.CURSOR_POINTING_HAND
		button.tooltip_text = "%s\n%s" % [entry.name, ABOUT[entry.state]]
		for style: StringName in [&"font_color", &"font_hover_color", &"font_pressed_color"]:
			button.add_theme_color_override(style, COLORS[entry.state])
		button.pressed.connect(func() -> void: picked.emit(entry.name))
		_list.add_child(button)
		_buttons[entry.name] = button

## What the window knows, a line a quest; for tests.
func lines() -> PackedStringArray:
	var out := PackedStringArray()
	for entry: Dictionary in _entries:
		out.append("%s: %s" % [entry.name, entry.text])
	return out

func quest_button(quest: String) -> Button:
	return _buttons.get(quest)
