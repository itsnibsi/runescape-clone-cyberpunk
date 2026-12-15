@tool
extends VBoxContainer
## The UI tab: the gallery's front end. The panels are game scripts, not `@tool`, so the stage (`gallery.tscn`) runs in
## the embedded game window; this tab lists its states, tells it which to show and reads back what failed to build.
## `GalleryModel` has the logic.

const Model := preload("res://addons/jig/gallery_model.gd")

signal open_script(path: String, line: int)
## The editor shows its Output or Debugger panel when a scene starts; the plugin answers by showing Jig again.
signal keep_open

const STAGE_SCENE := "res://gallery.tscn"
const SHEET_PATH := "res://.godot/jig/gallery_sheet.png"

var link: EditorDebuggerPlugin
var _names: Array = []
var _broken: Array = []
var _rows: Array = []
var _current := ""
var _collapsed := {}
var _open: Button
var _stop: Button
var _status: Label
var _search: LineEdit
var _list: ItemList
var _all: CheckButton
var _pause: CheckButton
var _step: Button
var _speed: OptionButton
var _reduced: CheckButton
var _sheet: Button
var _script: Button

func _ready() -> void:
	_build()
	link.reported.connect(_on_report)
	link.connection_changed.connect(_on_connection)
	_refresh()

func _build() -> void:
	size_flags_vertical = Control.SIZE_EXPAND_FILL
	var bar := HBoxContainer.new()
	add_child(bar)
	_open = _button(bar, "Open stage", "Run gallery.tscn in the game window (needs client-ext built)")
	_open.pressed.connect(_open_stage)
	_stop = _button(bar, "Stop", "Close the stage")
	_stop.pressed.connect(func() -> void: EditorInterface.stop_playing_scene())
	_button(bar, "Restart", "Build the shown state, or the sheet, afresh").pressed.connect(
		func() -> void: link.send(Model.CMD_RESTART))
	_all = CheckButton.new()
	_all.text = "All at once"
	_all.focus_mode = Control.FOCUS_NONE
	_all.toggled.connect(func(on: bool) -> void:
		if on:
			link.send(Model.CMD_ALL)
		elif _current != "":
			link.send(Model.CMD_STATE, [_current]))
	bar.add_child(_all)
	_sheet = _button(bar, "Contact sheet", "Every state in one PNG at 1920 px wide: %s" % SHEET_PATH)
	_sheet.pressed.connect(func() -> void:
		DirAccess.make_dir_recursive_absolute(ProjectSettings.globalize_path(SHEET_PATH).get_base_dir())
		_status.text = "Drawing the sheet..."
		link.send(Model.CMD_SHEET, [ProjectSettings.globalize_path(SHEET_PATH)]))
	_status = Label.new()
	_status.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	_status.text_overrun_behavior = TextServer.OVERRUN_TRIM_ELLIPSIS
	bar.add_child(_status)

	var split := HSplitContainer.new()
	split.size_flags_vertical = Control.SIZE_EXPAND_FILL
	add_child(split)
	var left := VBoxContainer.new()
	left.custom_minimum_size.x = 300
	split.add_child(left)
	_search = LineEdit.new()
	_search.placeholder_text = "Search states (words, any order)"
	_search.clear_button_enabled = true
	_search.text_changed.connect(func(_t: String) -> void: _refill())
	left.add_child(_search)
	_list = ItemList.new()
	_list.size_flags_vertical = Control.SIZE_EXPAND_FILL
	_list.item_selected.connect(_on_row)
	left.add_child(_list)

	var right := VBoxContainer.new()
	right.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	split.add_child(right)
	var nav := HBoxContainer.new()
	right.add_child(nav)
	_button(nav, "Previous", "The state before this one in the list").pressed.connect(func() -> void: _go(-1))
	_button(nav, "Next", "The state after this one in the list").pressed.connect(func() -> void: _go(1))
	_script = _button(nav, "Open panel script", "The script behind the shown state")
	_script.pressed.connect(func() -> void:
		if _current != "":
			open_script.emit(Model.script_for(_current), 1))
	var time := HBoxContainer.new()
	right.add_child(time)
	_pause = CheckButton.new()
	_pause.text = "Pause"
	_pause.focus_mode = Control.FOCUS_NONE
	_pause.toggled.connect(func(on: bool) -> void:
		link.send(Model.CMD_PAUSE, [on])
		_refresh())
	time.add_child(_pause)
	_step = _button(time, "Step", "One frame, while paused")
	_step.pressed.connect(func() -> void: link.send(Model.CMD_STEP))
	_speed = OptionButton.new()
	for speed: float in Model.SPEEDS:
		_speed.add_item(Model.speed_label(speed))
	_speed.select(Model.SPEEDS.find(1.0))
	_speed.tooltip_text = "Engine.time_scale on the stage"
	_speed.item_selected.connect(func(i: int) -> void: link.send(Model.CMD_SPEED, [Model.SPEEDS[i]]))
	time.add_child(_speed)
	_reduced = CheckButton.new()
	_reduced.text = "Reduced motion"
	_reduced.focus_mode = Control.FOCUS_NONE
	_reduced.toggled.connect(func(on: bool) -> void: link.send(Model.CMD_REDUCED, [on]))
	time.add_child(_reduced)
	var note := Label.new()
	note.text = "The state itself is drawn in the game window above (Game tab), at 1920 x 1080."
	note.autowrap_mode = TextServer.AUTOWRAP_WORD_SMART
	right.add_child(note)

func _button(parent: Control, text: String, tip: String) -> Button:
	var b := Button.new()
	b.text = text
	b.tooltip_text = tip
	parent.add_child(b)
	return b

func _open_stage() -> void:
	if link.is_connected_to_stage():
		return
	EditorInterface.play_custom_scene(STAGE_SCENE)
	_status.text = "Starting the stage..."
	keep_open.emit()
	await get_tree().create_timer(0.4).timeout
	keep_open.emit()

func _on_connection(connected: bool) -> void:
	if connected:
		keep_open.emit()
	if not connected:
		_names = []
		_broken = []
		_current = ""
		_status.text = "Stage closed."
		_refill()
	_refresh()

func _on_report(report: String, data: Array) -> void:
	match report:
		Model.REP_STATES:
			_names = data[0]
			_broken = []
			_status.text = "%d states." % _names.size()
			_refill()
			if not _names.is_empty():
				_show(_names[0])
		Model.REP_BROKEN:
			_broken = data[0]
			_status.text = "%d of %d states did not build: %s" % [_broken.size(), _names.size(), ", ".join(_broken)] \
				if not _broken.is_empty() else "All %d states build." % _names.size()
			_refill()
		Model.REP_RESTARTED:
			_status.text = "Rebuilt: %s (%s)" % [data[0], Time.get_time_string_from_system()]
		Model.REP_SHEET:
			_status.text = ("Sheet saved: %s" % data[0]) if data[1] else "The sheet drew, but some states did not build."
			if data[1]:
				OS.shell_open(data[0])
	_refresh()

func _refill() -> void:
	_rows = Model.rows(_names, _search.text, _broken, _collapsed)
	_list.clear()
	for row: Dictionary in _rows:
		var at := _list.add_item(row.text)
		if row.header:
			_list.set_item_custom_fg_color(at, Color(1.0, 0.75, 0.42))
		elif row.name == _current:
			_list.select(at)

func _on_row(index: int) -> void:
	var row: Dictionary = _rows[index]
	if row.header:
		var group: String = row.text.get_slice(" (", 0)
		_collapsed[group] = not _collapsed.get(group, false)
		_refill()
	else:
		_show(row.name)

func _show(state_name: String) -> void:
	_current = state_name
	_all.set_pressed_no_signal(false)
	link.send(Model.CMD_STATE, [state_name])
	_status.text = state_name
	_refill()
	_refresh()

func _go(step: int) -> void:
	var next := Model.neighbour(_names, _search.text, _current, step)
	if next != "":
		_show(next)

func _refresh() -> void:
	var live: bool = link.is_connected_to_stage()
	_open.disabled = live
	_stop.disabled = not live
	for control: Control in [_all, _sheet, _pause, _speed, _reduced, _script]:
		control.set("disabled", not live)
	_step.disabled = not live or not _pause.button_pressed
