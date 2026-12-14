@tool
extends EditorPlugin
## The Jig bottom panel. Tools mount as tabs of `dock` (see dock.gd); the Overview tab is the first.

const Bridge := preload("res://addons/jig/bridge.gd")
const Dock := preload("res://addons/jig/dock.gd")
const Overview := preload("res://addons/jig/overview.gd")
const Explorer := preload("res://addons/jig/explorer.gd")
const ExplorerModel := preload("res://addons/jig/explorer_model.gd")
const Model := preload("res://addons/jig/diagnostics_model.gd")

var dock: Dock
var _bridge: Node
var _overview: Control
var _explorer: Control

func _enter_tree() -> void:
	var settings := EditorInterface.get_editor_settings()
	if not settings.has_setting(Overview.EDITOR_SETTING):
		settings.set_setting(Overview.EDITOR_SETTING, Model.DEFAULT_EDITOR)
	_bridge = Bridge.new()
	dock = Dock.new()
	dock.name = "Jig"
	dock.custom_minimum_size.y = 260
	dock.add_child(_bridge)
	_overview = Overview.new()
	_overview.bridge = _bridge
	_overview.open_scene.connect(func(path: String) -> void: EditorInterface.open_scene_from_path(path))
	_overview.open_script.connect(_edit_script)
	dock.add_tab("Overview", _overview)
	_explorer = Explorer.new()
	_explorer.bridge = _bridge
	dock.add_tab("Content", _explorer)
	add_control_to_bottom_panel(dock, "Jig")
	if "--quit-after-jig-smoke" in OS.get_cmdline_user_args():
		_smoke.call_deferred()

func _exit_tree() -> void:
	if dock:
		remove_control_from_bottom_panel(dock)
		dock.queue_free()
		dock = null

func _edit_script(path: String, line: int) -> void:
	var script := load(path) as Script
	if script:
		EditorInterface.edit_script(script, maxi(line, 1), 0)

## `studio godot plugin`: the plugin loaded, and the bridge can run `studio` and the model can read its answer.
func _smoke() -> void:
	var problem := _explorer_problem()
	if problem != "":
		print("JIG_PLUGIN_FAIL: explorer: ", problem)
		get_tree().quit(1)
		return
	_bridge.finished.connect(func(id: String, result: Dictionary) -> void:
		if id != "doctor-smoke":
			return
		var parsed := Model.parse_doctor(result.stdout)
		if parsed.error == "" and not parsed.tools.is_empty():
			print("JIG_PLUGIN_OK")
			get_tree().quit(0)
		else:
			print("JIG_PLUGIN_FAIL: ", parsed.error, " ", result.stderr)
			get_tree().quit(1))
	if not _bridge.run("doctor-smoke", PackedStringArray(["doctor", "--json"])):
		print("JIG_PLUGIN_FAIL: could not start studio")
		get_tree().quit(1)

## The Content tab shows a committed index: the list, a search, and what a definition uses and is used by.
func _explorer_problem() -> String:
	var explorer: Control = _explorer
	explorer._show_index(ExplorerModel.parse_index(FileAccess.get_file_as_string("res://addons/jig/fixtures/index.json")), "")
	if explorer._list.item_count != 7:
		return "expected 7 definitions, got %d" % explorer._list.item_count
	explorer._search.text = "scrap"
	explorer._refill()
	if explorer._list.item_count != 1:
		return "search for scrap found %d" % explorer._list.item_count
	explorer._list.select(0)
	explorer._show_selected()
	if explorer._used_by.item_count != 2 or explorer._used_by.get_item_text(0) != "recipe.shiv":
		return "item.scrap_steel is used by %d things" % explorer._used_by.item_count
	explorer._follow("recipe.shiv")
	if explorer._current_key() != "recipe.shiv" or explorer._uses.item_count != 3:
		return "following recipe.shiv ended on %s" % explorer._current_key()
	explorer._unused.button_pressed = true
	if explorer._list.item_count != 2:
		return "unused shows %d, expected 2" % explorer._list.item_count
	explorer._unused.button_pressed = false
	explorer._search.text = ""
	explorer._group.button_pressed = true
	if explorer._list.item_count != 14 or not explorer._list.is_item_disabled(0):
		return "grouped list has %d rows, or a selectable header" % explorer._list.item_count
	explorer._sort.select(4)
	explorer._refill()
	explorer._follow("recipe.shiv")
	if explorer._current_key() != "recipe.shiv":
		return "following a reference in a grouped list ended on %s" % explorer._current_key()
	return ""
