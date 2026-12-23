extends GridContainer
## Buttons of which one is down: the player's choice, or what the server says it is.

## The player chose this one.
signal chosen(index: int)

## Which is down.
var picked := 0

var _buttons: Array[Button] = []

func _init(titles: PackedStringArray, tips: PackedStringArray, across: int, gap: int) -> void:
	columns = across
	mouse_filter = Control.MOUSE_FILTER_PASS
	add_theme_constant_override(&"h_separation", gap)
	add_theme_constant_override(&"v_separation", gap)
	for i in titles.size():
		var button := Button.new()
		button.text = titles[i]
		button.tooltip_text = tips[i] if i < tips.size() else ""
		button.toggle_mode = true
		button.focus_mode = Control.FOCUS_NONE
		button.mouse_default_cursor_shape = Control.CURSOR_POINTING_HAND
		button.size_flags_horizontal = Control.SIZE_EXPAND_FILL
		button.pressed.connect(func() -> void:
			show_pick(i)
			chosen.emit(i))
		add_child(button)
		_buttons.append(button)
	show_pick(0)

func show_pick(index: int) -> void:
	if index < 0 or index >= _buttons.size():
		return
	picked = index
	for i in _buttons.size():
		_buttons[i].set_pressed_no_signal(i == index)

func button(index: int) -> Button:
	return _buttons[index]
