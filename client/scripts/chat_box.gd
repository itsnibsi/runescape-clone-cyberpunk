extends VBoxContainer
## The Messages window: the lines above, the box to type in below. While the box has focus ("chat is active") the
## keyboard is its own; `Enter` sends and stays, `Esc` leaves and keeps what was typed.

const MAX_LINES := 3

var input := TextEdit.new()
var send_button := Button.new()
## Sends a message and returns whether it left. The box is only cleared when it did.
var send := Callable()
var max_chars := 300

func _init(messages: Control) -> void:
	mouse_filter = Control.MOUSE_FILTER_IGNORE
	add_theme_constant_override(&"separation", 0)
	messages.size_flags_vertical = Control.SIZE_EXPAND_FILL
	add_child(messages)

	var margin := MarginContainer.new()
	margin.mouse_filter = Control.MOUSE_FILTER_IGNORE
	for side: StringName in [&"margin_left", &"margin_right", &"margin_bottom"]:
		margin.add_theme_constant_override(side, 4)
	add_child(margin)
	var row := HBoxContainer.new()
	row.mouse_filter = Control.MOUSE_FILTER_IGNORE
	margin.add_child(row)

	input.theme_type_variation = &"ChatInput"
	input.placeholder_text = "Press Enter to chat…"
	input.wrap_mode = TextEdit.LINE_WRAPPING_BOUNDARY
	input.context_menu_enabled = false
	input.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	input.gui_input.connect(_on_input)
	input.text_changed.connect(_on_text_changed)
	input.resized.connect(_fit, CONNECT_DEFERRED)
	row.add_child(input)

	send_button.theme_type_variation = &"ChatSend"
	send_button.text = "Send"
	send_button.focus_mode = Control.FOCUS_NONE
	send_button.size_flags_vertical = Control.SIZE_SHRINK_END
	send_button.pressed.connect(submit)
	row.add_child(send_button)

func _ready() -> void:
	_fit()

func active() -> bool:
	return input.has_focus()

func activate() -> void:
	input.grab_focus()
	input.set_caret_column(input.text.length())

func deactivate() -> void:
	input.release_focus()

func submit() -> void:
	var text := _one_line(input.text).strip_edges()
	if text.is_empty() or not send.is_valid() or not send.call(text):
		return
	input.text = ""
	_fit()

func _on_input(event: InputEvent) -> void:
	if not (event is InputEventKey and event.pressed):
		return
	if event.keycode == KEY_ENTER or event.keycode == KEY_KP_ENTER:
		input.accept_event()
		if not event.echo:
			submit()
	elif event.keycode == KEY_ESCAPE:
		input.accept_event()
		deactivate()

## A message is one line of limited length, however it got into the box.
func _on_text_changed() -> void:
	var fitting := _one_line(input.text)
	if fitting != input.text:
		var caret := input.get_caret_column()
		for line in input.get_caret_line():
			caret += input.get_line(line).length() + 1
		input.text = fitting
		input.set_caret_column(mini(caret, fitting.length()))
	_fit()

func _one_line(text: String) -> String:
	return text.replace("\r", "").replace("\n", " ").replace("\t", " ").left(max_chars)

## As tall as its wrapped text, up to `MAX_LINES`; beyond that it scrolls.
func _fit() -> void:
	var lines := clampi(input.get_line_wrap_count(0) + 1, 1, MAX_LINES)
	var style := input.get_theme_stylebox("normal")
	input.custom_minimum_size.y = lines * input.get_line_height() \
		+ style.get_margin(SIDE_TOP) + style.get_margin(SIDE_BOTTOM)
