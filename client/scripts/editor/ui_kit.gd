## The editor's small controls, in the interface's look. None takes keyboard focus: keys belong to the viewport.

const UiTheme := preload("res://scripts/ui/ui_theme.gd")

static func button(text: String, tip: String, pressed: Callable, toggle := false) -> Button:
	var made := Button.new()
	made.text = text
	made.tooltip_text = tip
	made.focus_mode = Control.FOCUS_NONE
	made.toggle_mode = toggle
	made.pressed.connect(pressed)
	return made

static func label(text: String, color := UiTheme.DIM) -> Label:
	var made := Label.new()
	made.text = text
	made.add_theme_color_override(&"font_color", color)
	return made

## One of several: `choices` is `[[value, text, tip], ...]`, `picked.call(value)` when one is pressed.
static func segment(choices: Array, current: Variant, picked: Callable) -> HBoxContainer:
	var row := HBoxContainer.new()
	row.add_theme_constant_override(&"separation", 1)
	var group := ButtonGroup.new()
	for choice: Array in choices:
		var made := button(choice[1], choice[2], func() -> void: picked.call(choice[0]), true)
		made.button_group = group
		made.set_meta("value", choice[0])
		made.button_pressed = choice[0] == current
		row.add_child(made)
	return row

## Show `value` as the chosen one of a `segment`.
static func choose(row: Control, value: Variant) -> void:
	for child: Button in row.get_children():
		child.set_pressed_no_signal(child.get_meta("value") == value)

static func check(text: String, tip: String, on: bool, toggled: Callable) -> CheckBox:
	var made := CheckBox.new()
	made.text = text
	made.tooltip_text = tip
	made.button_pressed = on
	made.focus_mode = Control.FOCUS_NONE
	made.toggled.connect(toggled)
	return made

static func spin(low: float, high: float, step: float, value: float, changed: Callable) -> SpinBox:
	var made := SpinBox.new()
	made.min_value = low
	made.max_value = high
	made.step = step
	made.value = value
	made.value_changed.connect(changed)
	made.get_line_edit().text_submitted.connect(func(_text: String) -> void: made.get_line_edit().release_focus())
	return made
