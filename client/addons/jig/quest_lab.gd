@tool
extends VBoxContainer
## The Quest Lab tab: each quest's stages from `studio quest-graph`, where scripts write and read them, scenario runs
## with the events and script cost they produce, and a playtest started on the selected stage. It reads; the quest's
## TOML, its Luau and its scenarios stay the only place anything is decided.

const Model := preload("res://addons/jig/quest_model.gd")
const Graph := preload("res://addons/jig/quest_graph.gd")
const Opener := preload("res://addons/jig/opener.gd")
const CACHE := "res://.godot/jig_quests.json"

var bridge: Node
var _quests: Array = []
var _scenario_texts := {}
var _status: Label
var _refresh: Button
var _list: ItemList
var _title: Label
var _facts: Label
var _open_quest: Button
var _graph: Graph
var _detail: Label
var _written: ItemList
var _read: ItemList
var _playtest: Button
var _scenarios: ItemList
var _run: Button
var _events: ItemList
var _run_note: Label
var _written_sites: Array = []
var _read_sites: Array = []
var _scenario_names: Array = []
var _observed := {}  # quest key -> [from value, to value] pairs seen in runs this session
var _loaded := false

func _ready() -> void:
	_build()
	bridge.finished.connect(_on_finished)
	if FileAccess.file_exists(CACHE):
		_show_graph(Model.parse_graph(FileAccess.get_file_as_string(CACHE)), " (last run)")
	visibility_changed.connect(func() -> void:
		if is_visible_in_tree() and not _loaded:
			_load())

func _build() -> void:
	size_flags_vertical = Control.SIZE_EXPAND_FILL
	var bar := HBoxContainer.new()
	add_child(bar)
	_refresh = Button.new()
	_refresh.text = "Refresh"
	_refresh.tooltip_text = "studio quest-graph: reread every quest and the scripts that move it"
	_refresh.pressed.connect(_load)
	bar.add_child(_refresh)
	_status = Label.new()
	_status.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	bar.add_child(_status)

	var split := HSplitContainer.new()
	split.size_flags_vertical = Control.SIZE_EXPAND_FILL
	add_child(split)
	_list = ItemList.new()
	_list.custom_minimum_size.x = 220
	_list.item_selected.connect(func(_i: int) -> void: _show_quest())
	split.add_child(_list)

	var right := VBoxContainer.new()
	right.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	split.add_child(right)
	var head := HBoxContainer.new()
	right.add_child(head)
	_title = Label.new()
	_title.add_theme_font_size_override("font_size", 18)
	_title.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	head.add_child(_title)
	_open_quest = Button.new()
	_open_quest.text = "Open quest file"
	_open_quest.pressed.connect(func() -> void: _open(bridge.repo_root().path_join("content").path_join(_current().file), 1))
	head.add_child(_open_quest)
	_facts = Label.new()
	_facts.autowrap_mode = TextServer.AUTOWRAP_WORD_SMART
	right.add_child(_facts)

	var scroll := ScrollContainer.new()
	scroll.custom_minimum_size.y = 130
	scroll.horizontal_scroll_mode = ScrollContainer.SCROLL_MODE_DISABLED
	right.add_child(scroll)
	_graph = Graph.new()
	_graph.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	_graph.node_selected.connect(func(_i: int) -> void: _show_node())
	scroll.add_child(_graph)

	var node_row := HBoxContainer.new()
	node_row.custom_minimum_size.y = 120
	right.add_child(node_row)
	_detail = Label.new()
	_detail.autowrap_mode = TextServer.AUTOWRAP_WORD_SMART
	_detail.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	_detail.size_flags_stretch_ratio = 2.0
	node_row.add_child(_detail)
	_written = _site_list(node_row, "Written by (double-click to open)")
	_read = _site_list(node_row, "Read by")
	_written.item_activated.connect(func(i: int) -> void: _open_site(_written_sites, i))
	_read.item_activated.connect(func(i: int) -> void: _open_site(_read_sites, i))
	_playtest = Button.new()
	_playtest.text = "Playtest here"
	_playtest.tooltip_text = "studio play: start the game on this stage (needs a dev server and a debug build)"
	_playtest.pressed.connect(_start_playtest)
	right.add_child(_playtest)

	var lab := HBoxContainer.new()
	lab.size_flags_vertical = Control.SIZE_EXPAND_FILL
	right.add_child(lab)
	var scenario_box := VBoxContainer.new()
	scenario_box.custom_minimum_size.x = 260
	lab.add_child(scenario_box)
	var label := Label.new()
	label.text = "Scenarios that use this quest's var"
	scenario_box.add_child(label)
	_scenarios = ItemList.new()
	_scenarios.select_mode = ItemList.SELECT_MULTI
	_scenarios.size_flags_vertical = Control.SIZE_EXPAND_FILL
	scenario_box.add_child(_scenarios)
	_run = Button.new()
	_run.text = "Run selected (all if none)"
	_run.pressed.connect(_run_scenarios)
	scenario_box.add_child(_run)
	var event_box := VBoxContainer.new()
	event_box.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	lab.add_child(event_box)
	_run_note = Label.new()
	_run_note.text = "Events and script cost of a run appear here."
	event_box.add_child(_run_note)
	_events = ItemList.new()
	_events.size_flags_vertical = Control.SIZE_EXPAND_FILL
	event_box.add_child(_events)
	_show_none()

func _site_list(parent: Control, title: String) -> ItemList:
	var box := VBoxContainer.new()
	box.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	parent.add_child(box)
	var label := Label.new()
	label.text = title
	box.add_child(label)
	var list := ItemList.new()
	list.size_flags_vertical = Control.SIZE_EXPAND_FILL
	box.add_child(list)
	return list

# --- loading -------------------------------------------------------------------------------------------------

func _load() -> void:
	if bridge.run("quest-graph", PackedStringArray(["quest-graph"])):
		_refresh.disabled = true
		_status.text = "Reading quests..."

func _on_finished(id: String, result: Dictionary) -> void:
	match id:
		"quest-graph":
			_loaded = true
			_refresh.disabled = false
			var parsed := Model.parse_graph(result.stdout)
			if parsed.error != "":
				_status.text = "%s %s" % [parsed.error, result.stderr.left(200)]
				return
			var file := FileAccess.open(CACHE, FileAccess.WRITE)
			if file:
				file.store_string(result.stdout)
			_show_graph(parsed, "")
		"quest-run":
			_run.disabled = false
			var run := Model.parse_run(result.stdout)
			if run.error != "":
				_run_note.text = "%s %s" % [run.error, result.stderr.left(200)]
				return
			_show_run(run)
		"quest-playtest":
			_playtest.disabled = false
			_status.text = "Playtest ended." if result.stderr == "" else "Playtest: " + result.stderr.left(200)

func _show_graph(parsed: Dictionary, note: String) -> void:
	if parsed.error != "":
		_status.text = parsed.error
		return
	var keep := _current().get("key", "")
	_quests = parsed.quests
	_scenario_texts = _read_scenarios()
	_list.clear()
	for quest: Dictionary in _quests:
		_list.add_item("%s   %s" % [quest.key, quest.name])
	_status.text = "%d quests%s" % [_quests.size(), note]
	for i in _quests.size():
		if _quests[i].key == keep:
			_list.select(i)
	if _list.get_selected_items().is_empty() and not _quests.is_empty():
		_list.select(0)
	_show_quest()

## {scenario name: file text}, for finding which scenarios touch a quest.
func _read_scenarios() -> Dictionary:
	var out := {}
	var dir: String = bridge.repo_root().path_join(Model.SCENARIO_DIR)
	for file in DirAccess.get_files_at(dir):
		if file.ends_with(".toml"):
			out[file.trim_suffix(".toml")] = FileAccess.get_file_as_string(dir.path_join(file))
	return out

func _current() -> Dictionary:
	var picked := _list.get_selected_items()
	return {} if picked.is_empty() else _quests[picked[0]]

# --- one quest -----------------------------------------------------------------------------------------------

func _show_none() -> void:
	_title.text = "Select a quest"
	_facts.text = ""
	_open_quest.disabled = true
	_playtest.disabled = true
	_run.disabled = true
	_graph.set_quest({})
	_detail.text = ""
	_written.clear()
	_read.clear()
	_scenarios.clear()
	_events.clear()

func _show_quest() -> void:
	var quest := _current()
	if quest.is_empty():
		return _show_none()
	_title.text = "%s   (%s)" % [quest.name, quest.key]
	var parts := []
	for field: String in ["region", "difficulty", "length"]:
		if str(quest.get(field, "")) != "":
			parts.append("%s: %s" % [field.capitalize(), quest[field]])
	if not quest.get("requires", []).is_empty():
		parts.append("Requires: " + ", ".join(quest.requires))
	parts.append("var %s" % quest.var)
	parts.append(str(quest.file))
	_facts.text = "   ".join(parts)
	_open_quest.disabled = false
	_run.disabled = false
	_graph.set_quest(quest, _observed.get(quest.key, []))
	_scenario_names = Model.scenarios_for(quest, _scenario_texts)
	_scenarios.clear()
	for name: String in _scenario_names:
		_scenarios.add_item(name)
	_events.clear()
	_run_note.text = "%d scenarios use this quest. Events and script cost of a run appear here." % _scenario_names.size()
	_show_node()

func _show_node() -> void:
	var quest := _current()
	_written.clear()
	_read.clear()
	_written_sites = []
	_read_sites = []
	if quest.is_empty() or _graph.selected < 0:
		_detail.text = "Select a stage. Red-brown stages are never written by a script."
		_playtest.disabled = true
		return
	var node: Dictionary = quest.nodes[_graph.selected]
	var lines := [Model.node_label(node)]
	for text: String in node.steps:
		lines.append("Step: " + text)
	for text: String in node.log:
		lines.append("Log: " + text)
	if node.get("ending") != null:
		lines.append("Ending. Rewards: " + (", ".join(node.ending.rewards) if not node.ending.rewards.is_empty() else "none listed"))
	_detail.text = "\n".join(lines)
	_written_sites = node.written_by
	_read_sites = node.read_by
	for site: Dictionary in _written_sites:
		_written.add_item("%s:%d" % [site.file, int(site.line)])
	for site: Dictionary in _read_sites:
		_read.add_item("%s:%d" % [site.file, int(site.line)])
	_playtest.disabled = bridge.is_running("quest-playtest")

func _open_site(sites: Array, i: int) -> void:
	var site: Dictionary = sites[i]
	_open(Model.site_path(site, bridge.repo_root()), int(site.line))

func _open(path: String, line: int) -> void:
	var problem := Opener.open_external(path, line)
	if problem != "":
		_status.text = problem

# --- runs ----------------------------------------------------------------------------------------------------

func _run_scenarios() -> void:
	var chosen := []
	for i in _scenarios.get_selected_items():
		chosen.append(_scenario_names[i])
	if chosen.is_empty():
		chosen = _scenario_names
	if chosen.is_empty():
		_run_note.text = "No scenario uses this quest's var yet."
		return
	if bridge.run("quest-run", Model.run_args(chosen)):
		_run.disabled = true
		_run_note.text = "Running %d scenario(s)..." % chosen.size()

func _show_run(run: Dictionary) -> void:
	var quest := _current()
	_events.clear()
	var failed := 0
	var seen: Array = _observed.get(quest.get("key", ""), [])
	for entry: Dictionary in run.runs:
		var head := "%s  %s" % ["ok" if entry.ok else "FAIL", entry.name]
		_events.add_item(head)
		var at := _events.item_count - 1
		_events.set_item_custom_fg_color(at, Color(0.5, 0.85, 0.55) if entry.ok else Color(1, 0.45, 0.4))
		_events.set_item_selectable(at, false)
		for failure: String in entry.failures:
			_events.add_item("      " + failure)
		failed += 0 if entry.ok else 1
		var events := Model.quest_events(entry.timeline, quest)
		for edge: Array in Model.observed_edges(events, Model.start_value(entry.timeline, quest.var)):
			if edge not in seen:
				seen.append(edge)
		for event: Dictionary in events:
			_events.add_item("      [%d/%d] %s  %s" % [event.tick, event.beat, event.kind, event.text])
			if event.kind in ["QUEST_STARTED", "STAGE", "QUEST_COMPLETED"]:
				_events.set_item_custom_fg_color(_events.item_count - 1, Color(1, 0.8, 0.3))
		var cost := Model.heaviest(entry.timeline)
		if cost.budget > 0:
			_events.add_item("      heaviest script resume: %d of %d interrupts" % [cost.most, cost.budget])
	if not quest.is_empty():
		_observed[quest.key] = seen
		_graph.set_seen(seen)
	_run_note.text = "%d run, %d failed. Amber arrows are moves these runs made." % [run.runs.size(), failed]

func _start_playtest() -> void:
	var quest := _current()
	if quest.is_empty() or _graph.selected < 0:
		return
	var node: Dictionary = quest.nodes[_graph.selected]
	if bridge.run("quest-playtest", Model.playtest_args(quest, node, OS.get_executable_path())):
		_playtest.disabled = true
		_status.text = "Playtest: building, then starting the game on stage %d..." % int(node.value)
