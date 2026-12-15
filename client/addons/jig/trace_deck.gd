@tool
extends VBoxContainer
## The Trace tab: the trace and inspect commands without typing them. Buttons say a command in the running game (F5) and
## the server's answer lands in the output; the captures list replays a `::trace capture` bundle through `studio replay`.
## `TraceModel` has the logic, `JigLink` the line to the game.

const Model := preload("res://addons/jig/trace_model.gd")
const CAPTURE_DIRS := ["res://repro", "res://../repro"]

var link: EditorDebuggerPlugin
var bridge: Node
var _status: Label
var _buttons: Array[Control] = []
var _output: TextEdit
var _pin: TextEdit
var _command: LineEdit
var _captures: ItemList
var _replay: Button
## Command ids waiting for an answer, to the command said.
var _pending := {}
## Absolute paths of the listed captures, in list order.
var _paths: Array[String] = []
## A directory a capture was just saved to, listed as well.
var _extra_dir := ""

func _ready() -> void:
	_build()
	link.answered.connect(_on_answered)
	link.connection_changed.connect(func(_c: bool) -> void: _refresh())
	bridge.finished.connect(_on_finished)
	_refresh()
	_list_captures()

func _build() -> void:
	size_flags_vertical = Control.SIZE_EXPAND_FILL
	var bar := HBoxContainer.new()
	add_child(bar)
	_buttons.append(_button(bar, "Stages", "::trace stages: where the tick's time went since you last asked", "::trace stages"))
	_buttons.append(_button(bar, "Capture", "::trace capture: save this server's session to repro/ so it can be replayed", "::trace capture"))
	_buttons.append(_button(bar, "Inspect my tile", "::inspect: the tile you stand on, and who and what is on it", "::inspect"))
	_command = LineEdit.new()
	_command.placeholder_text = "Any command, Enter to say it (::inspect npc 1)"
	_command.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	_command.text_submitted.connect(func(text: String) -> void:
		if text.strip_edges() != "":
			_say(text.strip_edges())
			_command.clear())
	bar.add_child(_command)
	_buttons.append(_command)
	_status = Label.new()
	bar.add_child(_status)

	var split := HSplitContainer.new()
	split.size_flags_vertical = Control.SIZE_EXPAND_FILL
	add_child(split)
	var left := VBoxContainer.new()
	left.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	split.add_child(left)
	var head := HBoxContainer.new()
	left.add_child(head)
	var title := Label.new()
	title.text = "Output"
	title.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	head.add_child(title)
	_plain_button(head, "Copy", "Put the output on the clipboard").pressed.connect(
		func() -> void: DisplayServer.clipboard_set(_output.text))
	_plain_button(head, "Clear", "Empty the output").pressed.connect(func() -> void: _output.text = "")
	_output = _text_box()
	left.add_child(_output)

	var right := VBoxContainer.new()
	right.custom_minimum_size.x = 340
	split.add_child(right)
	var cap_head := HBoxContainer.new()
	right.add_child(cap_head)
	var cap_title := Label.new()
	cap_title.text = "Captures"
	cap_title.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	cap_head.add_child(cap_title)
	_plain_button(cap_head, "Refresh", "List the capture files again").pressed.connect(_list_captures)
	_replay = _plain_button(cap_head, "Replay", "Run the selected capture again with studio replay")
	_replay.pressed.connect(_run_replay)
	_replay.disabled = true
	_captures = ItemList.new()
	_captures.size_flags_vertical = Control.SIZE_EXPAND_FILL
	_captures.custom_minimum_size.y = 60
	_captures.item_selected.connect(func(_i: int) -> void: _replay.disabled = bridge.is_running("replay"))
	right.add_child(_captures)
	var pin_title := Label.new()
	pin_title.text = "Last inspect"
	right.add_child(pin_title)
	_pin = _text_box()
	right.add_child(_pin)

func _button(parent: Control, text: String, tip: String, command: String) -> Button:
	var button := _plain_button(parent, text, tip)
	button.pressed.connect(func() -> void: _say(command))
	return button

func _plain_button(parent: Control, text: String, tip: String) -> Button:
	var button := Button.new()
	button.text = text
	button.tooltip_text = tip
	button.focus_mode = Control.FOCUS_NONE
	parent.add_child(button)
	return button

func _text_box() -> TextEdit:
	var box := TextEdit.new()
	box.editable = false
	box.size_flags_vertical = Control.SIZE_EXPAND_FILL
	box.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	box.custom_minimum_size.y = 60
	return box

func _refresh() -> void:
	var up: bool = link.is_connected_to_game()
	for control: Control in _buttons:
		if control is Button:
			(control as Button).disabled = not up
		elif control is LineEdit:
			(control as LineEdit).editable = up
	_status.text = "Game connected." if up else "Start the game from this editor (F5) to use these."

func _say(command: String) -> void:
	var id: int = link.say(command)
	if id < 0:
		_status.text = "The game is not running."
		return
	_pending[id] = command
	_status.text = "Waiting for %s..." % command

## What the server said, a moment after a command (`TraceModel` decides how it is written).
func _on_answered(id: int, lines: Array) -> void:
	var command: String = _pending.get(id, "")
	_pending.erase(id)
	if command == "":
		return
	_status.text = "Game connected."
	_show_answer(command, lines)

func _show_answer(command: String, lines: Array) -> void:
	_output.text += Model.written(command, lines)
	_output.scroll_vertical = _output.get_line_count()
	if Model.is_inspect(command):
		_pin.text = "\n".join(lines)
	var saved := Model.saved_path(lines)
	if saved != "":
		_extra_dir = saved.get_base_dir()
		_list_captures()

# --- captures -------------------------------------------------------------------------------------------------

func _list_captures() -> void:
	_captures.clear()
	_paths.clear()
	var dirs: Array[String] = []
	for dir: String in CAPTURE_DIRS:
		dirs.append(Model.normal_path(ProjectSettings.globalize_path(dir)))
	if _extra_dir != "":
		dirs.append(Model.normal_path(_extra_dir))
	var seen := {}
	for dir in dirs:
		if not DirAccess.dir_exists_absolute(dir):
			continue
		var names := DirAccess.get_files_at(dir)
		names.sort()
		for file in names:
			if not file.ends_with(".json"):
				continue
			var path := dir.path_join(file)
			if seen.has(path.to_lower()):  # the same folder reached by two spellings
				continue
			seen[path.to_lower()] = true
			var info := Model.describe_capture(FileAccess.get_file_as_string(path))
			_captures.add_item(Model.capture_row(file, info))
			_captures.set_item_tooltip(_captures.item_count - 1, path)
			_paths.append(path)
	_replay.disabled = true

func _run_replay() -> void:
	var picked := _captures.get_selected_items()
	if picked.is_empty():
		return
	if bridge.run("replay", PackedStringArray(["replay", _paths[picked[0]]])):
		_replay.disabled = true
		_status.text = "Replaying..."

func _on_finished(id: String, result: Dictionary) -> void:
	if id != "replay":
		return
	_replay.disabled = _captures.get_selected_items().is_empty()
	var verdict := Model.replay_verdict(result)
	_output.text += "> studio replay\n%s %s\n" % ["same:" if verdict.ok else "DIFFERENT:", verdict.text]
	_output.scroll_vertical = _output.get_line_count()
	_status.text = "Replay passed." if verdict.ok else "Replay did not match."
