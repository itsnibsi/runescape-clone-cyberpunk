@tool
extends EditorPlugin
## The Jig bottom panel. Tools mount as tabs of `dock` (see dock.gd); the Overview tab is the first.

const Bridge := preload("res://addons/jig/bridge.gd")
const Dock := preload("res://addons/jig/dock.gd")
const Overview := preload("res://addons/jig/overview.gd")
const Explorer := preload("res://addons/jig/explorer.gd")
const QuestLab := preload("res://addons/jig/quest_lab.gd")
const UiAtlas := preload("res://addons/jig/ui_atlas.gd")
const TraceDeck := preload("res://addons/jig/trace_deck.gd")
const WorldTab := preload("res://addons/jig/world_tab.gd")
const WorldGizmo := preload("res://addons/jig/world_gizmo.gd")
const GalleryModel := preload("res://addons/jig/gallery_model.gd")
const GalleryLink := preload("res://addons/jig/gallery_link.gd")
const JigLink := preload("res://addons/jig/jig_link.gd")
const QuestModel := preload("res://addons/jig/quest_model.gd")
const ExplorerModel := preload("res://addons/jig/explorer_model.gd")
const Model := preload("res://addons/jig/diagnostics_model.gd")

var dock: Dock
var _bridge: Node
var _overview: Control
var _explorer: Control
var _quest_lab: Control
var _ui_atlas: Control
var _trace_deck: Control
var _world_tab: Control
var _world_gizmo: EditorNode3DGizmoPlugin
var _gallery_link: EditorDebuggerPlugin
var _jig_link: EditorDebuggerPlugin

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
	_quest_lab = QuestLab.new()
	_quest_lab.bridge = _bridge
	dock.add_tab("Quests", _quest_lab)
	_gallery_link = GalleryLink.new()
	add_debugger_plugin(_gallery_link)
	_jig_link = JigLink.new()
	add_debugger_plugin(_jig_link)
	_ui_atlas = UiAtlas.new()
	_ui_atlas.link = _gallery_link
	_ui_atlas.open_script.connect(_edit_script)
	_ui_atlas.keep_open.connect(func() -> void: make_bottom_panel_item_visible(dock))
	dock.add_tab("UI", _ui_atlas)
	_trace_deck = TraceDeck.new()
	_trace_deck.link = _jig_link
	_trace_deck.bridge = _bridge
	dock.add_tab("Trace", _trace_deck)
	_world_tab = WorldTab.new()
	_world_gizmo = WorldGizmo.new()
	add_node_3d_gizmo_plugin(_world_gizmo)
	_world_tab.bridge = _bridge
	_world_tab.gizmo = _world_gizmo
	dock.add_tab("World", _world_tab)
	add_control_to_bottom_panel(dock, "Jig")
	if "--quit-after-jig-smoke" in OS.get_cmdline_user_args():
		_smoke.call_deferred()
	elif "--quit-after-jig-live-smoke" in OS.get_cmdline_user_args():
		_live_smoke.call_deferred()

func _exit_tree() -> void:
	if _world_gizmo:
		_world_gizmo.show_markers([])
		remove_node_3d_gizmo_plugin(_world_gizmo)
		_world_gizmo = null
	if _jig_link:
		remove_debugger_plugin(_jig_link)
		_jig_link = null
	if _gallery_link:
		remove_debugger_plugin(_gallery_link)
		_gallery_link = null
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
	if problem == "":
		problem = _quest_lab_problem()
	if problem == "":
		problem = _ui_atlas_problem()
	if problem == "":
		problem = _trace_deck_problem()
	if problem != "":
		print("JIG_PLUGIN_FAIL: ", problem)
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

## The Quests tab shows a committed graph: the quests, a stage with the scripts that write it, and a scenario run.
func _quest_lab_problem() -> String:
	var lab: Control = _quest_lab
	lab._scenario_texts = {"crossing_pay_the_fine": 'vars = { "var.crossing" = 6 }'}
	lab._show_graph(QuestModel.parse_graph(FileAccess.get_file_as_string("res://addons/jig/fixtures/quests.json")), "")
	if lab._list.item_count != 3 or lab._current().key != "quest.crossing":
		return "expected 3 quests starting on crossing, got %d on %s" % [lab._list.item_count, lab._current().get("key", "?")]
	lab._graph.selected = 2
	lab._show_node()
	if lab._written.item_count != 1 or lab._written.get_item_text(0) != "quests/crossing.luau:9":
		return "appealing is written by %d sites" % lab._written.item_count
	lab._show_run(QuestModel.parse_run(FileAccess.get_file_as_string("res://addons/jig/fixtures/scenario_run.json")))
	if lab._events.item_count < 4:
		return "the run shows %d rows" % lab._events.item_count
	return ""

## The UI tab lists what a stage reports, grouped, marks what did not build, and filters.
func _ui_atlas_problem() -> String:
	var atlas: Control = _ui_atlas
	atlas._on_report(GalleryModel.REP_STATES, [["Inventory: empty", "Inventory: full", "Bank: all slots"]])
	if atlas._list.item_count != 5:
		return "ui: expected 2 headers and 3 states, got %d rows" % atlas._list.item_count
	atlas._on_report(GalleryModel.REP_BROKEN, [["Bank: all slots"]])
	if not atlas._list.get_item_text(4).begins_with("x  "):
		return "ui: a state that did not build is not marked"
	atlas._search.text = "bank"
	atlas._refill()
	if atlas._list.item_count != 2:
		return "ui: search for bank shows %d rows" % atlas._list.item_count
	atlas._search.text = ""
	atlas._refill()
	return ""

## The Trace tab, with no game running: its buttons are off, an answer is written to the output and pinned when it is an
## inspect, and a capture file is listed with what is in it.
func _trace_deck_problem() -> String:
	var deck: Control = _trace_deck
	if not deck._buttons.all(func(c: Control) -> bool: return (c is Button and c.disabled) or (c is LineEdit and not c.editable)):
		return "trace: a control is live with no game running"
	deck._show_answer("::inspect", ["Tile 1, 2, level 0: open"])
	if deck._pin.text != "Tile 1, 2, level 0: open" or not deck._output.text.begins_with("> ::inspect\n"):
		return "trace: an inspect answer was not written and pinned"
	deck._show_answer("::trace stages", ["Input 0.2 ms"])
	if deck._pin.text != "Tile 1, 2, level 0: open":
		return "trace: a stages answer replaced the pin"
	deck._extra_dir = ProjectSettings.globalize_path("res://addons/jig/fixtures")
	deck._list_captures()
	if deck._captures.item_count < 1 or not deck._captures.get_item_text(0).contains("ticks"):
		return "trace: the capture in fixtures/ is not listed (%d rows)" % deck._captures.item_count
	var before: int = deck._captures.item_count
	deck._extra_dir = ProjectSettings.globalize_path("res://addons/jig/fixtures").replace("/", "\\")  # as the server says it
	deck._list_captures()
	if deck._captures.item_count != before:
		return "trace: a folder spelled with backslashes listed its captures twice (%d, was %d)" % [deck._captures.item_count, before]
	return ""

## `studio godot ui-live`: the tab starts the stage as a game, the stage reports its states over the debugger channel, and
## the tab can build them all. Prints JIG_LIVE_OK or JIG_LIVE_FAIL.
func _live_smoke() -> void:
	get_tree().create_timer(60.0).timeout.connect(func() -> void:
		print("JIG_LIVE_FAIL: no answer from the stage in 60 s")
		get_tree().quit(1))
	var atlas: Control = _ui_atlas
	_gallery_link.reported.connect(func(report: String, _data: Array) -> void:
		if report == GalleryModel.REP_STATES:
			if atlas._names.is_empty():
				print("JIG_LIVE_FAIL: the stage reported no states")
				get_tree().quit(1)
				return
			_gallery_link.send(GalleryModel.CMD_ALL)
		elif report == GalleryModel.REP_BROKEN:
			var broken: Array = _data[0]
			if broken.is_empty():
				# The Trace tab's link to the same game: a command goes out and its (empty) answer comes back.
				_jig_link.answered.connect(func(_id: int, lines: Array) -> void:
					print("JIG_LIVE_OK: %d states, link answered with %d lines" % [atlas._names.size(), lines.size()])
					get_tree().quit(0))
				if _jig_link.say("::live-smoke") < 0:
					print("JIG_LIVE_FAIL: the Jig link did not connect")
					get_tree().quit(1)
			else:
				print("JIG_LIVE_FAIL: did not build: ", broken)
				get_tree().quit(1))
	atlas._open_stage()
