@tool
extends EditorPlugin
## The Jig bottom panel. Tools mount as tabs of `dock` (see dock.gd); the Overview tab is the first.

const Bridge := preload("res://addons/jig/bridge.gd")
const Dock := preload("res://addons/jig/dock.gd")
const Overview := preload("res://addons/jig/overview.gd")
const Model := preload("res://addons/jig/diagnostics_model.gd")

var dock: Dock
var _bridge: Node
var _overview: Control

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
