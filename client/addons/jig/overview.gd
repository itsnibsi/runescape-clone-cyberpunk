@tool
extends VBoxContainer
## The Overview tab: project health from `studio check --json` and `studio doctor --json`, and the diagnostics list.
## Nothing here waits on `studio`: buttons show a running state at once and the result arrives by signal.

const Model := preload("res://addons/jig/diagnostics_model.gd")
const CACHE := "res://.godot/jig_last_check.json"
const EDITOR_SETTING := "jig/external_editor"

signal open_scene(path: String)
signal open_script(path: String, line: int)

var bridge: Node
var _run_button: Button
var _play_button: Button
var _status: Label
var _steps: VBoxContainer
var _tools: VBoxContainer
var _counts: Label
var _category: OptionButton
var _search: LineEdit
var _tree: Tree
var _rows: Array = []
var _timer: Timer
var _checking_note := ""

func _ready() -> void:
	_build()
	bridge.finished.connect(_on_finished)
	_load_cache()
	_run_doctor()

func _build() -> void:
	size_flags_vertical = Control.SIZE_EXPAND_FILL
	var bar := HBoxContainer.new()
	add_child(bar)
	_run_button = Button.new()
	_run_button.text = "Run Checks"
	_run_button.tooltip_text = "studio check --json: format, lint, tests, content (a few minutes)"
	_run_button.pressed.connect(_run_checks)
	bar.add_child(_run_button)
	_play_button = Button.new()
	_play_button.text = "Playtest"
	_play_button.tooltip_text = "studio play: builds the server and client extension, then starts the game"
	_play_button.pressed.connect(_playtest)
	bar.add_child(_play_button)
	_status = Label.new()
	_status.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	bar.add_child(_status)

	var split := HSplitContainer.new()
	split.size_flags_vertical = Control.SIZE_EXPAND_FILL
	add_child(split)

	var left := VBoxContainer.new()
	left.custom_minimum_size.x = 280
	split.add_child(left)
	_counts = Label.new()
	_counts.autowrap_mode = TextServer.AUTOWRAP_WORD_SMART
	left.add_child(_counts)
	left.add_child(_heading("Checks"))
	_steps = VBoxContainer.new()
	left.add_child(_steps)
	left.add_child(_heading("Tools"))
	_tools = VBoxContainer.new()
	left.add_child(_tools)

	var right := VBoxContainer.new()
	right.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	split.add_child(right)
	var filters := HBoxContainer.new()
	right.add_child(filters)
	_category = OptionButton.new()
	_category.item_selected.connect(func(_i: int) -> void: _refill())
	filters.add_child(_category)
	_search = LineEdit.new()
	_search.placeholder_text = "Filter by code, file, key or message"
	_search.clear_button_enabled = true
	_search.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	_search.text_changed.connect(func(_t: String) -> void: _refill())
	filters.add_child(_search)
	_tree = Tree.new()
	_tree.columns = 4
	_tree.column_titles_visible = true
	for i in 4:
		_tree.set_column_title(i, ["Code", "Category", "Where", "Message"][i])
	_tree.set_column_expand(0, false)
	_tree.set_column_custom_minimum_width(0, 130)
	_tree.set_column_expand(1, false)
	_tree.set_column_custom_minimum_width(1, 90)
	_tree.set_column_expand(2, false)
	_tree.set_column_custom_minimum_width(2, 260)
	_tree.hide_root = true
	_tree.size_flags_vertical = Control.SIZE_EXPAND_FILL
	_tree.item_activated.connect(_open_selected)
	right.add_child(_tree)

	_timer = Timer.new()
	_timer.wait_time = 1.0
	_timer.timeout.connect(_tick)
	add_child(_timer)
	_fill_categories([])

func _heading(text: String) -> Label:
	var label := Label.new()
	label.text = text
	label.add_theme_font_size_override("font_size", 16)
	return label

# --- running studio -------------------------------------------------------------------------------------------

func _run_checks() -> void:
	if bridge.run("check", PackedStringArray(["check", "--json"])):
		_run_button.disabled = true
		_checking_note = "Checking"
		_timer.start()
		_tick()

func _run_doctor() -> void:
	bridge.run("doctor", PackedStringArray(["doctor", "--json"]))

func _playtest() -> void:
	if bridge.run("play", PackedStringArray(["play", "--godot", OS.get_executable_path()])):
		_play_button.disabled = true
		_status.text = "Building, then starting the game..."

func _tick() -> void:
	if bridge.is_running("check"):
		_status.text = "%s... %d s" % [_checking_note, int(bridge.elapsed("check"))]

func _on_finished(id: String, result: Dictionary) -> void:
	match id:
		"check":
			_timer.stop()
			_run_button.disabled = false
			var parsed := Model.parse_check(result.stdout)
			if parsed.error != "":
				_status.text = "Checks failed to run. " + _tail(result.stderr)
				return
			_save_cache(result.stdout)
			_show_check(parsed, "")
		"doctor":
			_show_doctor(Model.parse_doctor(result.stdout), result.stderr)
		"play":
			_play_button.disabled = false
			_status.text = "Game started." if not result.stdout.contains("FAIL") else _tail(result.stdout)

func _tail(text: String) -> String:
	var lines := text.strip_edges().split("\n")
	return "\n".join(lines.slice(maxi(lines.size() - 4, 0)))

# --- showing results ------------------------------------------------------------------------------------------

func _show_check(parsed: Dictionary, note: String) -> void:
	_rows = parsed.rows
	_status.text = ("All checks passed." if parsed.ok else "Checks failed: %d diagnostic(s)." % _rows.size()) + note
	_clear(_steps)
	for step in parsed.steps:
		var detail := ""
		if step.diagnostics > 0:
			detail = " (%d)" % step.diagnostics
		elif step.status == "fail" and not step.output.is_empty():
			detail = ": " + str(step.output[0]).left(60)
		_steps.add_child(_line("%s  %s%s" % [_mark(step.status), step.name, detail], _colour(step.status)))
	var parts := []
	for key in parsed.counts:
		parts.append("%d %s" % [parsed.counts[key], key])
	parts.sort()
	_counts.text = ", ".join(parts) if not parts.is_empty() else "No content counts yet: run the checks."
	_fill_categories(Model.categories(_rows))
	_refill()

func _show_doctor(parsed: Dictionary, stderr: String) -> void:
	_clear(_tools)
	if parsed.error != "":
		_tools.add_child(_line("doctor did not run. " + _tail(stderr), Color.INDIAN_RED))
		return
	for tool in parsed.tools:
		var text := "%s  %s" % [_mark(tool.status), tool.name]
		if tool.found != "":
			text += " " + tool.found
		if tool.status != "ok" and tool.pin != "":
			text += " (pin %s)" % tool.pin
		_tools.add_child(_line(text, _colour(tool.status)))

func _fill_categories(names: Array) -> void:
	var previous := _category.get_item_text(_category.selected) if _category.item_count > 0 else ""
	_category.clear()
	_category.add_item("All categories")
	for name in names:
		_category.add_item(name)
	for i in _category.item_count:
		if _category.get_item_text(i) == previous:
			_category.select(i)

func _refill() -> void:
	_tree.clear()
	var root := _tree.create_item()
	var category := "" if _category.selected <= 0 else _category.get_item_text(_category.selected)
	for row in Model.filter_rows(_rows, category, _search.text):
		var item := _tree.create_item(root)
		item.set_text(0, row.code)
		item.set_text(1, row.category)
		var where: String = row.file if row.file != "" else "(no file)"
		if row.line > 0:
			where += ":%d" % row.line
		if row.key != "":
			where += "  " + row.key
		item.set_text(2, where)
		item.set_text(3, row.message)
		item.set_tooltip_text(3, row.message + ("\n" + row.action if row.action != "" else ""))
		item.set_metadata(0, row)

func _line(text: String, colour: Color) -> Label:
	var label := Label.new()
	label.text = text
	label.add_theme_color_override("font_color", colour)
	return label

func _clear(box: Control) -> void:
	for child in box.get_children():
		child.queue_free()

func _mark(status: String) -> String:
	match status:
		"ok":
			return "ok  "
		"skip", "warn":
			return "skip" if status == "skip" else "warn"
		"miss":
			return "miss"
	return "FAIL"

func _colour(status: String) -> Color:
	match status:
		"ok":
			return Color.LIME_GREEN
		"skip", "warn":
			return Color.GOLDENROD
	return Color.INDIAN_RED

# --- opening a diagnostic -------------------------------------------------------------------------------------

func _open_selected() -> void:
	var item := _tree.get_selected()
	if item == null:
		return
	var row: Dictionary = item.get_metadata(0)
	var path := Model.resolve_path(row, bridge.repo_root())
	if path == "":
		_status.text = "%s has no file to open." % row.code
		return
	var res := Model.to_res_path(path, bridge.repo_root().path_join("client"))
	match Model.target_kind(path):
		"scene" when res != "":
			open_scene.emit(res)
		"script" when res != "":
			open_script.emit(res, row.line)
		_:
			_open_external(path, row.line)

func _open_external(path: String, line: int) -> void:
	var settings := EditorInterface.get_editor_settings()
	var template: String = settings.get_setting(EDITOR_SETTING) if settings.has_setting(EDITOR_SETTING) else Model.DEFAULT_EDITOR
	var spec := Model.external_command(template, path, line, OS.get_name() == "Windows")
	if spec.is_empty():
		OS.shell_open(path)
	elif OS.create_process(spec[0], PackedStringArray(spec[1])) < 0:
		_status.text = "Could not start `%s`; change %s in Editor Settings." % [spec[0], EDITOR_SETTING]

# --- remembering the last check -------------------------------------------------------------------------------

func _save_cache(text: String) -> void:
	var file := FileAccess.open(CACHE, FileAccess.WRITE)
	if file:
		file.store_string(text)

func _load_cache() -> void:
	if not FileAccess.file_exists(CACHE):
		_status.text = "No checks run yet."
		return
	var parsed := Model.parse_check(FileAccess.get_file_as_string(CACHE))
	if parsed.error == "":
		_show_check(parsed, " (last run)")
