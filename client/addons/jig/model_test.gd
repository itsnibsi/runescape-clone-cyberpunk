extends SceneTree
## Tests the diagnostics model against committed `studio` output.
## Run: godot --headless --path client -s res://addons/jig/model_test.gd  (prints JIG_TEST_OK or JIG_TEST_FAIL)

const Model := preload("res://addons/jig/diagnostics_model.gd")
const Explorer := preload("res://addons/jig/explorer_model.gd")
const Quests := preload("res://addons/jig/quest_model.gd")
const GalleryModel := preload("res://addons/jig/gallery_model.gd")
const LinkModel := preload("res://addons/jig/link_model.gd")
const TraceModel := preload("res://addons/jig/trace_model.gd")
const WorldModel := preload("res://addons/jig/world_model.gd")
const DIR := "res://addons/jig/fixtures/"

var _failures: Array[String] = []

func _init() -> void:
	_check_ok_document()
	_check_failed_document()
	_not_json_and_wrong_shape()
	_filtering()
	_paths_and_targets()
	_external_command()
	_doctor()
	_explorer()
	_explorer_ordering()
	_quests()
	_gallery()
	_link()
	_trace()
	_world()
	if _failures.is_empty():
		print("JIG_TEST_OK")
		quit(0)
	else:
		for failure in _failures:
			print("JIG_TEST_FAIL: ", failure)
		quit(1)

func _eq(got: Variant, want: Variant, what: String) -> void:
	if typeof(got) != typeof(want) or got != want:
		_failures.append("%s: got %s, wanted %s" % [what, str(got), str(want)])

func _fixture(name: String) -> String:
	return FileAccess.get_file_as_string(DIR + name)

func _check_ok_document() -> void:
	var r := Model.parse_check(_fixture("check_ok.json"))
	_eq(r.error, "", "ok: no error")
	_eq(r.ok, true, "ok: ok")
	_eq(r.steps.size(), 5, "ok: steps")
	_eq(r.steps[4].status, "skip", "ok: skipped step kept")
	_eq(r.rows.size(), 0, "ok: no rows")
	_eq(r.counts.get("item"), 35, "ok: item count")
	_eq(r.counts.get("map_square"), 34, "ok: map squares")

func _check_failed_document() -> void:
	var r := Model.parse_check(_fixture("check_fail.json"))
	_eq(r.ok, false, "fail: ok")
	_eq(r.rows.size(), 3, "fail: rows")
	_eq(r.counts.size(), 0, "fail: no counts")
	var row: Dictionary = r.rows[0]
	_eq(row.code, "LN-CONTENT-004", "row code")
	_eq(row.file, "data/items.toml", "row file")
	_eq(row.line, 42, "row line is an int")
	_eq(row.key, "item.scrap_steel", "row key")
	_eq(row.step, "content-check", "row step")
	_eq(r.rows[1].line, 0, "null line becomes 0")
	_eq(r.rows[1].key, "", "null key becomes empty")
	_eq(r.rows[2].file, "", "null file becomes empty")
	_eq(r.steps[1].output.size(), 2, "failed step keeps its output lines")
	_eq(r.steps[2].diagnostics, 3, "step knows its diagnostic count")

func _not_json_and_wrong_shape() -> void:
	_eq(Model.parse_check("error: could not compile `studio`").error != "", true, "prose is an error")
	_eq(Model.parse_check("").error != "", true, "empty is an error")
	_eq(Model.parse_check("[1,2]").error != "", true, "an array is an error")
	_eq(Model.parse_check('{"ok":true}').error != "", true, "no steps is an error")
	_eq(Model.parse_check("  " + _fixture("check_ok.json") + "\n").error, "", "surrounding whitespace is fine")

func _filtering() -> void:
	var rows: Array = Model.parse_check(_fixture("check_fail.json")).rows
	_eq(Model.categories(rows), ["definition", "reference", "schema"], "categories sorted")
	_eq(Model.filter_rows(rows, "", "").size(), 3, "no filter")
	_eq(Model.filter_rows(rows, "reference", "").size(), 1, "by category")
	_eq(Model.filter_rows(rows, "", "STAGES").size(), 1, "text is case-insensitive, on the message")
	_eq(Model.filter_rows(rows, "", "crossing.toml").size(), 1, "text matches the file")
	_eq(Model.filter_rows(rows, "", "LN-CONTENT-012").size(), 1, "text matches the code")
	_eq(Model.filter_rows(rows, "schema", "stages").size(), 0, "both filters apply")

func _paths_and_targets() -> void:
	var row := {"file": "data/items.toml"}
	_eq(Model.resolve_path(row, "D:/p"), "D:/p/content/data/items.toml", "content-relative path")
	_eq(Model.resolve_path({"file": ""}, "D:/p"), "", "no file, no path")
	_eq(Model.target_kind("D:/p/client/areas/a.tscn"), "scene", ".tscn opens as a scene")
	_eq(Model.target_kind("D:/p/client/main.gd"), "script", ".gd opens in the script editor")
	_eq(Model.target_kind("D:/p/content/scripts/server/q.luau"), "external", ".luau goes to the external editor")
	_eq(Model.target_kind("D:/p/content/data/items.toml"), "external", ".toml goes to the external editor")
	_eq(Model.to_res_path("D:/p/client/areas/a.tscn", "D:/p/client"), "res://areas/a.tscn", "inside the project")
	_eq(Model.to_res_path("D:/p/content/data/a.toml", "D:/p/client"), "", "outside the project")
	_eq(Model.to_res_path("D:/p/client2/a.gd", "D:/p/client"), "", "a sibling with the same prefix is outside")

func _external_command() -> void:
	var template := "code --goto {file}:{line}"
	_eq(Model.external_command(template, "D:/p/a.toml", 7, false), ["code", ["--goto", "D:/p/a.toml:7"]], "unix")
	_eq(Model.external_command(template, "D:/p/a.toml", 7, true), ["cmd", ["/c", "code", "--goto", "D:/p/a.toml:7"]], "windows goes through cmd")
	_eq(Model.external_command(template, "a b.toml", 0, false), ["code", ["--goto", "a b.toml:1"]], "line 0 becomes 1, a space stays one argument")
	_eq(Model.external_command("", "a.toml", 3, false), [], "empty template means the OS default")

func _doctor() -> void:
	var d := Model.parse_doctor(_fixture("doctor.json"))
	_eq(d.error, "", "doctor: no error")
	_eq(d.ok, false, "doctor: not ok")
	_eq(d.tools.size(), 3, "doctor: tools")
	_eq(d.tools[1].pin, "4.8", "doctor: pin")
	_eq(d.tools[2].found, "", "doctor: null found is empty")
	_eq(d.tools[2].status, "miss", "doctor: status")
	_eq(Model.parse_doctor("nope").error != "", true, "doctor: prose is an error")

func _explorer() -> void:
	var index := Explorer.parse_index(_fixture("index.json"))
	_eq(index.error, "", "index: no error")
	_eq(index.entries.size(), 7, "index: entries")
	_eq(Explorer.kinds(index.entries), ["item", "npc", "object", "recipe", "shop"], "index: kinds sorted")
	_eq(index.entries[0].key, "item.ration_bar", "index: entries sorted by key")
	_eq(index.entries[0].name, "Ration bar", "index: name")
	_eq(Explorer.filter(index.entries, "", "").size(), 7, "filter: none")
	_eq(Explorer.filter(index.entries, "item", "").size(), 3, "filter: by kind")
	_eq(Explorer.filter(index.entries, "", "MATERIALS").size(), 1, "filter: text matches the file, any case")
	_eq(Explorer.filter(index.entries, "", "bel").size(), 2, "filter: text matches key and name")
	_eq(Explorer.filter(index.entries, "npc", "shiv").size(), 0, "filter: both apply")
	_eq(Explorer.used_by(index, "item.scrap_steel"), ["recipe.shiv", "script:quests/foreman_odum.luau"], "used by")
	_eq(Explorer.used_by(index, "npc.shopkeeper_bel"), [], "used by nothing")
	_eq(Explorer.uses(index, "recipe.shiv"), ["item.scrap_steel", "item.shiv", "object.workbench"], "uses")
	_eq(Explorer.reference_path(index, "recipe.shiv", "D:/p"), "D:/p/content/data/recipes/fabrication.toml", "path of a definition")
	_eq(Explorer.reference_path(index, "script:quests/q.luau", "D:/p"), "D:/p/content/scripts/server/quests/q.luau", "path of a script")
	_eq(Explorer.reference_path(index, "map:20_0", "D:/p"), "D:/p/content/maps/20_0.toml", "path of a map square")
	_eq(Explorer.reference_path(index, "item.nothing", "D:/p"), "", "unknown key has no path")
	_eq(Explorer.parse_index("error: cargo").error != "", true, "index: prose is an error")
	_eq(Explorer.parse_index('{"version":9,"definitions":{},"used_by":{}}').error != "", true, "index: other version refused")
	_eq(Explorer.name_problem("lost_dog"), "", "name: fine")
	_eq(Explorer.name_problem("Lost Dog") != "", true, "name: spaces and capitals refused")
	_eq(Explorer.name_problem("") != "", true, "name: empty refused")
	_eq(Explorer.new_args("quest", "lost_dog"), PackedStringArray(["new", "quest", "lost_dog"]), "new: args")

func _explorer_ordering() -> void:
	var index := Explorer.parse_index(_fixture("index.json"))
	var keys := func(entries: Array) -> Array:
		return entries.map(func(e: Dictionary) -> String: return e.key)
	_eq(keys.call(Explorer.sort_entries(index.entries, "key", index)).size(), 7, "sort: keeps every entry")
	_eq(keys.call(Explorer.sort_entries(index.entries, "name", index)), ["npc.shopkeeper_bel", "shop.junction_stall", "item.ration_bar", "item.scrap_steel", "item.shiv", "object.workbench", "recipe.shiv"], "sort: name, unnamed last")
	_eq(keys.call(Explorer.sort_entries(index.entries, "id", index)), ["shop.junction_stall", "item.scrap_steel", "npc.shopkeeper_bel", "recipe.shiv", "item.ration_bar", "object.workbench", "item.shiv"], "sort: id, ties by key")
	_eq(keys.call(Explorer.sort_entries(index.entries, "file", index)), ["item.ration_bar", "item.shiv", "item.scrap_steel", "npc.shopkeeper_bel", "object.workbench", "recipe.shiv", "shop.junction_stall"], "sort: file")
	_eq(keys.call(Explorer.sort_entries(index.entries, "used", index)), ["item.ration_bar", "item.scrap_steel", "item.shiv", "object.workbench", "shop.junction_stall", "npc.shopkeeper_bel", "recipe.shiv"], "sort: most used first, ties by key")
	_eq(keys.call(Explorer.sort_entries(index.entries, "nonsense", index)).size(), 7, "sort: unknown mode is key order")
	_eq(keys.call(Explorer.unreferenced(index.entries, index)), ["npc.shopkeeper_bel", "recipe.shiv"], "unreferenced")
	var grouped := Explorer.rows(Explorer.sort_entries(index.entries, "key", index), true)
	_eq(grouped.size(), 7 + 7, "group: a header for each of the 7 files")
	_eq(grouped[0], {"header": "data/items/food.toml"}, "group: first header")
	_eq(grouped[1].key, "item.ration_bar", "group: its entry follows")
	_eq(Explorer.rows(index.entries, false).size(), 7, "no grouping, no headers")
	var shared := [{"key": "item.b", "file": "a.toml"}, {"key": "item.a", "file": "a.toml"}, {"key": "item.c", "file": "b.toml"}]
	var rows := Explorer.rows(shared, true)
	_eq(rows.map(func(r: Dictionary) -> String: return r.get("header", r.get("key"))), ["a.toml", "item.b", "item.a", "b.toml", "item.c"], "group: order within a file is the order given")


func _quests() -> void:
	var graph := Quests.parse_graph(_fixture("quests.json"))
	_eq(graph.error, "", "quests: no error")
	_eq(graph.quests.size(), 3, "quests: count")
	_eq(graph.quests[0].key, "quest.crossing", "quests: sorted, crossing first")
	var crossing: Dictionary = graph.quests[0]
	_eq(crossing.nodes.size(), 7, "quests: crossing has 7 stages")
	_eq(Quests.node_label(crossing.nodes[2]), "2  appealing", "quests: node label")
	_eq(int(crossing.nodes[2].written_by[0].line), 9, "quests: appealing is written at line 9")
	_eq(Quests.site_path({"file": "quests/crossing.luau", "line": 9}, "/r"), "/r/content/scripts/server/quests/crossing.luau", "quests: site path")
	_eq(Quests.parse_graph("nope").error != "", true, "quests: not JSON")
	_eq(Quests.parse_graph('{"version": 9, "quests": {}}').error != "", true, "quests: wrong version")
	_eq(Quests.layout(5, Vector2(100, 50), Vector2(10, 10), 330), [Vector2(0, 0), Vector2(110, 0), Vector2(220, 0), Vector2(0, 60), Vector2(110, 60)], "quests: layout wraps")
	var made := {"nodes": [{"value": 1}, {"value": 2}], "edges": [{"from": 1, "to": 2}, {"from": 1, "to": 2}, {"from": 2, "to": 9}]}
	_eq(Quests.edge_indices(made), [[0, 1]], "quests: edges between nodes, once")
	_eq(Quests.indices(made, [[2, 1], [1, 5]]), [[1, 0]], "quests: value pairs as indices")
	var texts := {"a": 'vars = { "var.crossing" = 3 }', "b": 'var = "var.crossing_other"', "c": "x"}
	_eq(Quests.scenarios_for(crossing, texts), ["a"], "quests: scenarios that touch the var")
	_eq(Quests.run_args(["a", "b"]), PackedStringArray(["test", "--scenarios", "--json", "a", "b"]), "quests: run args")

	var run := Quests.parse_run(_fixture("scenario_run.json"))
	_eq(run.error, "", "run: no error")
	_eq(run.runs.size(), 1, "run: one scenario")
	_eq(run.runs[0].ok, true, "run: it passed")
	var events := Quests.quest_events(run.runs[0].timeline, crossing)
	var kinds := events.map(func(e: Dictionary) -> String: return e.kind)
	_eq("INV" in kinds, false, "run: inventory lines are left out")
	_eq("SCRIPT" in kinds, true, "run: script cost is kept")
	var stages := events.filter(func(e: Dictionary) -> bool: return e.kind in ["QUEST_STARTED", "STAGE", "QUEST_COMPLETED"])
	_eq(stages.map(func(e: Dictionary) -> String: return e.text), ["1  fined", "6  fine_paid"], "run: the quest's own stages, named")
	_eq(stages[0].kind, "QUEST_STARTED", "run: first move is QUEST_STARTED")
	_eq(Quests.heaviest(run.runs[0].timeline).budget, 100000, "run: the budget")
	_eq(Quests.heaviest(run.runs[0].timeline).most > 0, true, "run: the heaviest resume")
	_eq(Quests.parse_event("[14/2] VARS var.crossing=1 var.x=-2").kind, "VARS", "event: kind")
	_eq(Quests.var_changes(Quests.parse_event("[14/2] VARS var.crossing=1 var.x=-2")), {"var.crossing": 1, "var.x": -2}, "event: var changes")
	_eq(Quests.parse_event("junk"), {}, "event: junk")
	var ending := {"var": "var.q", "nodes": [{"value": 0, "name": null, "ending": null}, {"value": 1, "name": "asked", "ending": null}, {"value": 2, "name": "done", "ending": {"rewards": []}}]}
	var seen := Quests.quest_events([{"tick": 1, "beat": 0, "kind": "VARS", "text": "var.q=0"}, {"tick": 5, "beat": 0, "kind": "VARS", "text": "var.q=2"}], ending)
	_eq(seen[0].kind, "QUEST_COMPLETED", "run: an ending completes the quest")
	# The first VARS is where the character starts, not a move.
	var mid := Quests.quest_events([{"tick": 1, "beat": 0, "kind": "VARS", "text": "var.q=1"}, {"tick": 5, "beat": 0, "kind": "VARS", "text": "var.q=2"}], ending)
	_eq(mid.size(), 1, "run: a start mid-quest is no event")
	_eq(Quests.observed_edges(mid, 1), [[1, 2]], "run: observed edge from the start value")
	var two := [{"kind": "STAGE", "value": 2}, {"kind": "SAY"}, {"kind": "QUEST_COMPLETED", "value": 4}, {"kind": "STAGE", "value": 2}]
	_eq(Quests.observed_edges(two, 1), [[1, 2], [2, 4], [4, 2]], "run: observed edges in order")
	_eq(Quests.observed_edges(two + two, 1), [[1, 2], [2, 4], [4, 2]], "run: each edge once")
	_eq(Quests.start_value([Quests.parse_event("[1/0] VARS var.q=3 var.z=1")], "var.q"), 3, "run: start value")

	var node: Dictionary = {"value": 3, "place": [240, 52, -1]}
	_eq(Quests.playtest_args({"var": "var.crossing"}, node, "/g"), PackedStringArray(["play", "--godot", "/g", "--cmd=::tele 240 52 -1;::var crossing 3"]), "playtest: args")
	_eq(Quests.playtest_args({"var": "var.crossing"}, {"value": 0, "place": null}, "/g")[3], "--cmd=::var crossing 0", "playtest: no place")

func _gallery() -> void:
	var names := ["Inventory: empty", "Inventory: full, smallest window", "Bank: all slots", "Shop: no money", "Workbench: nothing carried"]
	_eq(GalleryModel.group_of(names[1]), "Inventory", "gallery: group")
	_eq(GalleryModel.group_of("Plain"), "Plain", "gallery: group without a colon")
	_eq(GalleryModel.filter(names, "").size(), 5, "gallery: empty search keeps all")
	_eq(GalleryModel.filter(names, "FULL inv"), [names[1]], "gallery: words in any order and case")
	_eq(GalleryModel.filter(names, "zzz"), [], "gallery: nothing found")
	var groups := GalleryModel.grouped(names)
	_eq(groups.map(func(g: Dictionary) -> String: return g.group), ["Inventory", "Bank", "Shop", "Workbench"], "gallery: groups in first-seen order")
	_eq(groups[0].names.size(), 2, "gallery: two inventory states")
	var rows := GalleryModel.rows(names, "", [names[2]])
	_eq(rows.size(), 9, "gallery: 4 headers and 5 states")
	_eq(rows[0], {"text": "Inventory (2)", "name": "", "header": true}, "gallery: header row")
	_eq(rows[4].text.begins_with("x  "), true, "gallery: broken state is marked")
	_eq(GalleryModel.rows(names, "", [], {"Inventory": true}).size(), 7, "gallery: collapsed group hides its states")
	_eq(GalleryModel.neighbour(names, "", names[4], 1), names[0], "gallery: next wraps")
	_eq(GalleryModel.neighbour(names, "", names[0], -1), names[4], "gallery: previous wraps")
	_eq(GalleryModel.neighbour(names, "inventory", "Bank: all slots", 1), names[0], "gallery: from outside the filter, first")
	_eq(GalleryModel.neighbour(names, "zzz", names[0], 1), "", "gallery: no neighbour in an empty list")
	_eq(GalleryModel.script_for("Bank: all slots"), "res://scripts/ui/bank_panel.gd", "gallery: panel script")
	_eq(GalleryModel.script_for("Workbench: x"), "res://scripts/ui/make_panel.gd", "gallery: station falls back to make panel")
	_eq(GalleryModel.script_for("Quest card: finished"), "res://scripts/ui/quest_card.gd", "gallery: a family named with a space")
	for family: String in GalleryModel.PANELS:
		_eq(ResourceLoader.exists(GalleryModel.PANELS[family]), true, "gallery: %s's script exists" % family)
	_eq(GalleryModel.message("state"), "jig_gallery:state", "gallery: message name")

## The game's end of the Trace tab's link: lines heard after a command go back with its id once things have gone quiet.
func _link() -> void:
	var x := LinkModel.Exchange.new()
	_eq(x.ready(0), [], "link: nothing asked, nothing ready")
	x.ask(1, "::trace stages", 1000)
	x.hear("Input 0.2 ms", 1100)
	x.hear("Pathfinding 0.4 ms", 1200)
	_eq(x.ready(1300), [], "link: still talking, not ready")
	_eq(x.ready(1200 + LinkModel.QUIET_MS), [{"id": 1, "lines": ["Input 0.2 ms", "Pathfinding 0.4 ms"]}], "link: quiet, answered")
	_eq(x.ready(9999), [], "link: answered once")
	x.ask(2, "::inspect", 5000)
	_eq(x.ready(5000 + LinkModel.QUIET_MS), [{"id": 2, "lines": []}], "link: no reply is an empty answer")
	x.ask(3, "::noisy", 6000)
	for i in 10:
		x.hear("line %d" % i, 6000 + i * 400)
	_eq(x.ready(6000 + LinkModel.MAX_MS).size(), 1, "link: a steady stream is cut off after MAX_MS")
	x.hear("a stray line", 20000)
	_eq(x.ready(30000), [], "link: lines nobody asked for are dropped")
	_eq(LinkModel.message("say"), "jig_link:say", "link: message name")

## The Trace tab: what a capture file says of itself, what a replay's output means, and how answers are written down.
func _trace() -> void:
	var good := '{"format":1,"seed":1,"dev":true,"complete":true,"ticks":637,"digest":5,"inputs":[{"tick":1},{"tick":2}]}'
	var info := TraceModel.describe_capture(good)
	_eq([info.error, info.ticks, info.inputs, info.complete], ["", 637, 2, true], "trace: a capture's summary")
	_eq(TraceModel.describe_capture('{"format":1,"complete":false,"ticks":3,"inputs":[]}').complete, false, "trace: incomplete shows")
	_eq(TraceModel.describe_capture("not json").error != "", true, "trace: prose is an error")
	_eq(TraceModel.describe_capture("[1]").error != "", true, "trace: an array is an error")
	_eq(TraceModel.capture_row("a.json", info), "a   637 ticks, 2 inputs", "trace: row")
	_eq(TraceModel.capture_row("b.json", {"error": "x"}), "b   unreadable", "trace: unreadable row")
	_eq(TraceModel.capture_row("c.json", {"error": "", "ticks": 1, "inputs": 1, "complete": false}), "c   1 ticks, 1 inputs, incomplete", "trace: incomplete row")
	var same := TraceModel.replay_verdict({"stdout": "replayed 637 ticks and 2 inputs: same world (digest 00ab)", "stderr": ""})
	_eq(same.ok, true, "trace: same world is a pass")
	var differs := TraceModel.replay_verdict({"stdout": "", "stderr": "replay: tick 40 differs"})
	_eq([differs.ok, differs.text], [false, "replay: tick 40 differs"], "trace: a difference is shown as said")
	_eq(TraceModel.replay_verdict({"stdout": "", "stderr": ""}).ok, false, "trace: no output is not a pass")
	_eq(TraceModel.saved_path(["x", "Saved C:/a/repro/cap-9.json (9 ticks, 3 inputs). Replay: studio replay \"C:/a/repro/cap-9.json\""]), "C:/a/repro/cap-9.json", "trace: path of a saved capture")
	_eq(TraceModel.saved_path(["Could not save repro/x.json: denied"]), "", "trace: no path when it failed")
	_eq(TraceModel.normal_path("D:\\Dev\\a\\client\\repro"), "D:/Dev/a/client/repro", "trace: backslashes become slashes")
	_eq(TraceModel.normal_path("D:/Dev/a/client/../client/repro/"), "D:/Dev/a/client/repro", "trace: dots and a trailing slash go")
	_eq(TraceModel.is_inspect("::inspect npc 3"), true, "trace: inspect command")
	_eq(TraceModel.is_inspect("::inspection"), false, "trace: not a longer word")
	_eq(TraceModel.written("::inspect", ["Tile 1, 2"]), "> ::inspect\nTile 1, 2\n", "trace: an answer as written")
	_eq(TraceModel.written("::tick pause", []), "> ::tick pause\n(no reply)\n", "trace: silence is said")

func _world() -> void:
	var good := WorldModel.parse(FileAccess.get_file_as_string(DIR + "world_doctor_ok.json"))
	_eq([good.ok, good.rows.size(), good.error], [true, 0, ""], "world: a clean run")
	_eq(good.summary.begins_with("world doctor: 109974"), true, "world: the summary is kept")
	var bad := WorldModel.parse(FileAccess.get_file_as_string(DIR + "world_doctor_fail.json"))
	_eq([bad.ok, bad.rows.size()], [false, 2], "world: a failing run")
	_eq(bad.rows[0].tile, Vector3i(22, 29, 0), "world: a tile is read")
	_eq(bad.rows[1].tile, null, "world: no tile stays null")
	_eq(bad.rows[1].file, "anchors.toml", "world: the file is kept")
	_eq(WorldModel.label(bad.rows[0]), "LN-CONTENT-014  object.teller_window  (22, 29, level 0)", "world: a row's label")
	_eq(WorldModel.parse("not json").error != "", true, "world: prose is an error")
	_eq(WorldModel.tile_of(Vector3(22.5, 0.0, -29.5)), Vector2i(22, 29), "world: a node's tile, north is -z")
	var placed := [
		{"path": "Town/A", "key": "object.teller_window", "origin": Vector3(22.5, 0.0, -29.5)},
		{"path": "Town/B", "key": "object.crate", "origin": Vector3(22.5, 0.0, -29.5)},
		{"path": "Town/C", "key": "object.teller_window", "origin": Vector3(5.5, 0.0, -1.5)},
	]
	_eq(WorldModel.match_nodes(placed, "object.teller_window", Vector2i(22, 29)), ["Town/A"], "world: key and tile pick the node")
	_eq(WorldModel.match_nodes(placed, "", Vector2i(22, 29)), ["Town/A", "Town/B"], "world: no key takes whatever stands there")
	var marks := WorldModel.markers(bad.rows + [{"code": "LN-WORLD-001", "tile": Vector3i(22, 29, 0)}, {"code": "LN-WORLD-001", "tile": Vector3i(22, 29, 0)}, {"code": "LN-WORLD-001", "tile": Vector3i(3, 4, 1)}])
	_eq(marks.size(), 2, "world: one marker per tile, rows without a tile have none")
	_eq(marks[0].centre, Vector3(22.5, 0.0, -29.5), "world: a marker stands mid-tile, north is -z")
	_eq(marks[0].codes, ["LN-CONTENT-014", "LN-WORLD-001"], "world: the codes on one tile are kept once each")
	_eq(marks[1].centre, Vector3(3.5, 3.0, -4.5), "world: a marker on level 1 is a storey up")
	_eq(WorldModel.markers([]), [], "world: no rows, no markers")
