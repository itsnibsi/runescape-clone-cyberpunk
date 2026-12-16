extends VBoxContainer
## The Messages window: the lines above, the box to type in below. While the box has focus ("chat is active") the
## keyboard is its own; `Enter` sends and stays, or leaves when the line is empty; `Esc` leaves and keeps what was typed. A click outside the window also
## leaves (`world_view.gd`), so game keys are not typed by accident.

const UiTheme := preload("res://scripts/ui/ui_theme.gd")
const PROMPT := "Press Enter to chat…"

## The screen the lines sit in: the part of the window that can let clicks through.
var well := PanelContainer.new()
var input := LineEdit.new()
var send_button := Button.new()
## Sends a message and returns whether it left. The box is only cleared when it did.
var send := Callable()
## The `::` commands `Tab` completes (developer builds fill it).
var completions := PackedStringArray()
var max_chars := 300:
	set(value):
		max_chars = value
		input.max_length = value

func _init(messages: Control) -> void:
	mouse_filter = Control.MOUSE_FILTER_IGNORE
	add_theme_constant_override(&"separation", UiTheme.TIGHT)
	# The lines sit in a screen set into the window; the text keeps its own padding inside it.
	well.theme_type_variation = &"Inset"
	well.mouse_filter = Control.MOUSE_FILTER_PASS
	well.size_flags_vertical = Control.SIZE_EXPAND_FILL
	messages.size_flags_vertical = Control.SIZE_EXPAND_FILL
	well.add_child(messages)
	add_child(well)

	var row := HBoxContainer.new()
	row.mouse_filter = Control.MOUSE_FILTER_IGNORE
	add_child(row)

	input.theme_type_variation = &"ChatInput"
	input.placeholder_text = PROMPT
	input.focus_entered.connect(func() -> void: input.placeholder_text = "")
	input.focus_exited.connect(func() -> void: input.placeholder_text = PROMPT)
	input.context_menu_enabled = false
	input.max_length = max_chars
	input.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	input.gui_input.connect(_on_input)
	input.text_changed.connect(_on_text_changed)
	row.add_child(input)

	send_button.theme_type_variation = &"ChatSend"
	send_button.text = "Send"
	send_button.focus_mode = Control.FOCUS_NONE
	send_button.pressed.connect(submit)
	row.add_child(send_button)

func active() -> bool:
	return input.has_focus()

func activate() -> void:
	input.grab_focus()
	input.edit()
	input.caret_column = input.text.length()

func deactivate() -> void:
	input.release_focus()

func submit() -> void:
	var text := _one_line(input.text).strip_edges()
	if text.is_empty() or not send.is_valid() or not send.call(text):
		return
	_remember(text)
	input.clear()
	# Sent: the box lets go, so that the next keys are the game's again (asked for 2026-12-14; it used to keep focus).
	deactivate()

## What was sent, oldest first; `Up` and `Down` walk through it. `_back` is how far back we are: 0 is the line being typed.
var history: PackedStringArray = []
var _back := 0
var _draft := ""
const MOST_REMEMBERED := 100

func _remember(text: String) -> void:
	_back = 0
	_draft = ""
	if history.is_empty() or history[-1] != text:
		history.append(text)
	if history.size() > MOST_REMEMBERED:
		history.remove_at(0)

## One step back (1) or forward (-1) through what was sent.
func _recall(step: int) -> void:
	var to := clampi(_back + step, 0, history.size())
	if to == _back:
		return
	if _back == 0:
		_draft = input.text
	_back = to
	input.text = _draft if to == 0 else history[history.size() - to]
	input.caret_column = input.text.length()

## Put `text` in the line and send it, as if typed.
func submit_text(text: String) -> void:
	input.text = text
	submit()

func _on_input(event: InputEvent) -> void:
	if not (event is InputEventKey and event.pressed):
		return
	if event.keycode == KEY_ENTER or event.keycode == KEY_KP_ENTER:
		input.accept_event()
		if event.echo:
			return
		if _one_line(input.text).strip_edges().is_empty():
			deactivate()
		else:
			submit()
	elif event.keycode == KEY_ESCAPE:
		input.accept_event()
		deactivate()
	elif event.keycode == KEY_UP or event.keycode == KEY_DOWN:
		input.accept_event()
		_recall(1 if event.keycode == KEY_UP else -1)
	elif event.keycode == KEY_TAB and input.text.begins_with("::"):
		input.accept_event()
		_tab()
		input.caret_column = input.text.length()

## Tab completes; when that gets no further (`::` alone, or `::s` with several fits) each further Tab takes the next
## command that fits, from the text as it was before the first of them.
func _tab() -> void:
	if input.text != _cycle_shown:
		_cycle_base = input.text
		_cycle_at = -1
	var done := complete(_cycle_base, completions)
	if done == _cycle_base and _cycle_base.begins_with("::") and not _cycle_base.contains(" "):
		var fits := matching(_cycle_base, completions)
		if not fits.is_empty():
			_cycle_at = (_cycle_at + 1) % fits.size()
			done = fits[_cycle_at]
	input.text = done
	_cycle_shown = done

var _cycle_base := ""
var _cycle_shown := ""
var _cycle_at := -1

## The names in `names` that start with `text`.
static func matching(text: String, names: PackedStringArray) -> PackedStringArray:
	var fits: PackedStringArray = []
	for name in names:
		if name.begins_with(text):
			fits.append(name)
	return fits

## `text` with its first word taken as far as the commands in `names` agree: to a whole name (and a space) when only one
## fits, to the part they share when several do, and untouched when none do or the first word is done.
static func complete(text: String, names: PackedStringArray) -> String:
	if not text.begins_with("::") or text.contains(" "):
		return text
	var fits := matching(text, names)
	if fits.is_empty():
		return text
	if fits.size() == 1:
		return fits[0] + " "
	var shared_part := fits[0]
	for name in fits:
		while not name.begins_with(shared_part):
			shared_part = shared_part.left(shared_part.length() - 1)
	return shared_part

## A message is one line, however it got into the box.
func _on_text_changed(text: String) -> void:
	var fitting := _one_line(text)
	if fitting != text:
		var caret := input.caret_column
		input.text = fitting
		input.caret_column = caret

func _one_line(text: String) -> String:
	return text.replace("\r", "").replace("\n", " ").replace("\t", " ").left(max_chars)
