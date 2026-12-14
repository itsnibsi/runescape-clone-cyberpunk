extends SceneTree
## Tests the diagnostics model against committed `studio` output.
## Run: godot --headless --path client -s res://addons/jig/model_test.gd  (prints JIG_TEST_OK or JIG_TEST_FAIL)

const Model := preload("res://addons/jig/diagnostics_model.gd")
const Explorer := preload("res://addons/jig/explorer_model.gd")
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
	_eq(row.code, "RB-CONTENT-004", "row code")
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
	_eq(Model.filter_rows(rows, "", "RB-CONTENT-012").size(), 1, "text matches the code")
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

