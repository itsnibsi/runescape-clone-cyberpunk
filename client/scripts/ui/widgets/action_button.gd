## A button that is pressed, not tabbed to: no focus ring, a hand over it, and `pressed` called on a click.

static func make(text: String, pressed: Callable) -> Button:
	var button := Button.new()
	button.text = text
	button.focus_mode = Control.FOCUS_NONE
	button.mouse_default_cursor_shape = Control.CURSOR_POINTING_HAND
	button.pressed.connect(pressed)
	return button
