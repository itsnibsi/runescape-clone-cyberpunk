extends SceneTree
## Exporter tests: `godot --headless --path client -s res://addons/map_export/export_test.gd`.
## Builds small scenes in code and prints `EXPORT_OK` or `EXPORT_FAIL:<reason>`.

const DIR := "res://addons/map_export/"

var _failures := PackedStringArray()

func _initialize() -> void:
	var exporter: Script = load(DIR + "exporter.gd")
	if exporter == null:
		print("EXPORT_FAIL:no exporter")
		quit(1)
		return
	for test: Callable in [_exact_output.bind(exporter), _bad_scenes.bind(exporter), _movement.bind(exporter),
			_squares.bind(exporter), _models, _budgets, _palette.bind(exporter), _items.bind(exporter), _levels.bind(exporter),
			_painted.bind(exporter), _shaping.bind(exporter), _templates, _hierarchy, _toolbar, _erase]:
		# A script error stops a test and yields null, which must not read as a pass.
		if test.call() != true:
			_failures.append("%s did not finish" % test.get_method())
	for failure in _failures:
		print("EXPORT_FAIL:", failure)
	if _failures.is_empty():
		print("EXPORT_OK")
	quit(0 if _failures.is_empty() else 1)

## A 3x2 patch with one water tile painted over it, a turned fence inside a folder node, an NPC and the spawn.
func _exact_output(exporter: Script) -> bool:
	var root := _area()
	_ground(root, "Dirt", "dirt", Vector2i(3, 2), Vector3(4, 0, -7))
	_ground(root, "Pond", "water", Vector2i(1, 1), Vector3(6, 0, -8))
	var folder := Node3D.new()
	folder.position = Vector3(4, 0, -7)
	root.add_child(folder)
	var fence := _add(folder, "map_object", "Fence", Vector3(1.5, 0, -1.5))
	fence.key = "object.chain_fence"
	fence.rotation_degrees.y = 90.0
	var npc := _add(root, "map_npc_spawn", "Mara", Vector3(4.5, 0, -7.5))
	npc.key = "npc.dockhand_mara"
	_add(root, "map_player_spawn", "Spawn", Vector3(4.5, 0, -8.5))

	var expected := "\n".join([
		"# Generated from the area scenes. Do not edit.",
		"version = 2",
		"square = { x = 0, y = 0 }",
		"spawn = { x = 4, y = 8 }",
		"",
		"[ground]",
		"rows = [",
		_rows({8: [4, "ddw"], 7: [4, "ddd"]}),
		"]",
		"",
		"[[object]]",
		"key = \"object.chain_fence\"",
		"x = 5",
		"y = 8",
		"rot = 1",
		"",
		"[[npc]]",
		"key = \"npc.dockhand_mara\"",
		"x = 4",
		"y = 7",
		""])
	var result: Dictionary = exporter.export_areas([root])
	if not result.errors.is_empty():
		_failures.append("unexpected errors: %s" % [result.errors])
	elif result.files.keys() != ["0_0.toml"] or result.files["0_0.toml"] != expected:
		_failures.append("output differs:\n%s" % [result.files])
	root.free()
	return true

## A wandering NPC, and one with route stops as child nodes, in the order of the children.
func _items(exporter: Script) -> bool:
	var root := _area()
	_ground(root, "G", "dirt", Vector2i(4, 4), Vector3.ZERO)
	var lying := _add(root, "map_item_spawn", "Scrap", Vector3(1.5, 0, -2.5))
	lying.key = "item.scrap_steel"
	var result: Dictionary = exporter.export_areas([root])
	root.free()
	var written := str(result.files.get("0_0.toml", ""))
	if not result.errors.is_empty() or not written.contains("[[item]]\nkey = \"item.scrap_steel\"\nx = 1\ny = 2\n"):
		print("ITEMS: ", result.errors, written.right(200))
		return false
	return true

func _movement(exporter: Script) -> bool:
	var root := _area()
	_ground(root, "Floor", "dirt", Vector2i(8, 8), Vector3(0, 0, 0))
	var stroller := _add(root, "map_npc_spawn", "Stroller", Vector3(1.5, 0, -1.5))
	stroller.key = "npc.a"
	stroller.wander = 3
	var walker := _add(root, "map_npc_spawn", "Walker", Vector3(2.5, 0, -2.5))
	walker.key = "npc.b"
	# Stops are children, so their positions are relative to the NPC.
	_add(walker, "map_waypoint", "First", Vector3(3, 0, 0))
	_add(walker, "map_waypoint", "Second", Vector3(3, 0, -4))
	var result: Dictionary = exporter.export_areas([root])
	var written: String = result.files.get("0_0.toml", "")
	if not result.errors.is_empty() 			or not written.contains("key = \"npc.a\"
x = 1
y = 1
wander = 3
") 			or not written.contains("key = \"npc.b\"
x = 2
y = 2
route = [[5, 2], [5, 6]]
"):
		_failures.append("movement: %s %s" % [result.errors, written.right(200)])
	root.free()
	_expect_error(exporter, "Loose", "belongs under an NPC", func(area: Node3D) -> void:
		_add(area, "map_waypoint", "Loose", Vector3(1.5, 0, -1.5)))
	return true

## The 64 row lines of a square, northernmost first; `patches` maps a local y to `[local x, letters]`.
func _rows(patches: Dictionary) -> String:
	var lines := PackedStringArray()
	for y in range(63, -1, -1):
		var row := ".".repeat(64)
		if patches.has(y):
			var at: int = patches[y][0]
			var letters: String = patches[y][1]
			row = row.substr(0, at) + letters + row.substr(at + letters.length())
		lines.append("  \"%s\"," % row)
	return "\n".join(lines)

## Ground across a border and at negative coordinates, two areas sharing a square, and what they may not share.
func _squares(exporter: Script) -> bool:
	var west := _area()
	_ground(west, "Border", "dirt", Vector2i(4, 1), Vector3(-2, 0, 0))
	var east := _area()
	_ground(east, "Shared", "grass", Vector2i(2, 1), Vector3(10, 0, 0))
	var result: Dictionary = exporter.export_areas([west, east])
	var names: Array = result.files.keys()
	names.sort()
	if not result.errors.is_empty() or names != ["-1_0.toml", "0_0.toml"]:
		_failures.append("squares: %s %s" % [names, result.errors])
	else:
		if not result.files["-1_0.toml"].contains(_rows({0: [62, "dd"]})):
			_failures.append("west square is wrong")
		if not result.files["0_0.toml"].contains(_rows({0: [0, "dd........mm"]})):
			_failures.append("shared square is wrong")
	east.free()

	var clash := _area()
	_ground(clash, "Clash", "grass", Vector2i(1, 1), Vector3(0, 0, 0))
	_add(clash, "map_player_spawn", "Mine", Vector3(0.5, 0, -0.5))
	_add(west, "map_player_spawn", "Theirs", Vector3(1.5, 0, -0.5))
	var errors: PackedStringArray = exporter.export_areas([west, clash]).errors
	var all := "\n".join(errors)
	if errors.size() != 2 or not all.contains("ground overlaps") or not all.contains("second player spawn"):
		_failures.append("overlap and spawns across areas: %s" % [errors])
	west.free()
	clash.free()
	return true

## Painted ground lands tile for tile, rows north to south, holes left open, and later rectangles paint over it.
func _painted(exporter: Script) -> bool:
	var root := _area()
	var paint: Node3D = load(DIR + "nodes/map_paint.gd").new()
	paint.rows = PackedStringArray(["m.d", "gcw"])
	paint.position = Vector3(2, 0, -1)
	root.add_child(paint)
	_ground(root, "Over", "dirt", Vector2i(1, 1), Vector3(3, 0, -1))
	var result: Dictionary = exporter.export_areas([root])
	if not result.errors.is_empty() or not result.files["0_0.toml"].contains(_rows({1: [2, "gdw"], 2: [2, "m.d"]})):
		_failures.append("painted ground: %s" % [result.errors])
	paint.rows = PackedStringArray(["x"])
	if exporter.export_areas([root]).errors.is_empty():
		_failures.append("an unknown letter was accepted")
	root.free()
	return true

## An area below ground, and an upper floor inside a ground-level area: each level gets its own files, and the same
## tile may have ground on every level.
func _levels(exporter: Script) -> bool:
	var street := _area()
	_ground(street, "Street", "dirt", Vector2i(2, 2), Vector3(0, 0, -2))
	var upstairs: Node3D = load(DIR + "nodes/map_level.gd").new()
	upstairs.name = "Upstairs"
	upstairs.plane = 1
	upstairs.position = Vector3(0, 3, 0)
	street.add_child(upstairs)
	_ground(upstairs, "Floor", "concrete", Vector2i(1, 1), Vector3(0, 0, -2))
	_add(upstairs, "map_object", "Crate", Vector3(0.5, 0, -1.5)).key = "object.crate"
	var cellar := _area()
	cellar.plane = -1
	_ground(cellar, "Cellar", "concrete", Vector2i(1, 1), Vector3(0, 0, -2))
	var result: Dictionary = exporter.export_areas([street, cellar])
	var names: Array = result.files.keys()
	names.sort()
	if not result.errors.is_empty() or names != ["0_0.L-1.toml", "0_0.L1.toml", "0_0.toml"]:
		_failures.append("levels: %s %s" % [names, result.errors])
	else:
		var up: String = result.files["0_0.L1.toml"]
		if not up.contains("square = { x = 0, y = 0, level = 1 }") or not up.contains("key = \"object.crate\""):
			_failures.append("upper floor is wrong:
%s" % up)
		if not result.files["0_0.L-1.toml"].contains("level = -1 }"):
			_failures.append("cellar is wrong")
		if result.files["0_0.toml"].contains("object.crate") or result.files["0_0.toml"].contains("level ="):
			_failures.append("the upper floor leaked onto the street")
	street.free()
	cellar.free()
	return true

## Hills add up first; then flattening and ramps override them, in the order they are placed. Heights are written in
## quarter metres.
func _shaping(exporter: Script) -> bool:
	var root := _area()
	_ground(root, "Floor", "dirt", Vector2i(64, 64), Vector3.ZERO)
	# Placed before the hill it levels: flattening still comes after every hill.
	var level := _add(root, "map_hill", "Level", Vector3(10, 0, -10))
	level.mode = "flatten"
	level.size = Vector2i(4, 2)
	level.skirt = 2.0
	level.height = 1.0
	var hill := _add(root, "map_hill", "Hill", Vector3(12, 0, -11))
	hill.radius = 3.0
	hill.top = 1.0
	hill.height = 4.0
	var ramp := _add(root, "map_hill", "Ramp", Vector3(30, 0, -30))
	ramp.mode = "ramp"
	ramp.size = Vector2i(4, 2)
	ramp.height = -2.0
	ramp.end_height = 0.0
	var side := _add(root, "map_hill", "Side", Vector3(40, 0, -40))
	side.mode = "ramp"
	side.size = Vector2i(2, 2)
	side.along = "north"
	side.end_height = 1.0
	side.height = 0.0
	var result: Dictionary = exporter.export_areas([root])
	if not result.errors.is_empty():
		_failures.append("shaping: %s" % [result.errors])
		root.free()
		return true
	var heights := _heights_of(result.files["0_0.toml"])
	# [x, y, quarter metres]
	for want: Array in [[10, 10, 4], [14, 12, 4], [12, 11, 4], [15, 11, 2], [16, 11, 0], [30, 30, -8], [32, 31, -4],
			[34, 32, 0], [29, 30, 0], [31, 33, 0], [40, 40, 0], [41, 41, 2], [42, 42, 4]]:
		var got: int = heights[63 - want[1]][want[0]]
		if got != want[2]:
			_failures.append("height at %d, %d is %d, not %d" % [want[0], want[1], got, want[2]])
	root.free()
	_expect_error(exporter, "Thin", "wider than the top", func(area: Node3D) -> void:
		_add(area, "map_hill", "Thin", Vector3(2, 0, -2)).top = 20.0)
	_expect_error(exporter, "Round", "needs a size", func(area: Node3D) -> void:
		_add(area, "map_hill", "Round", Vector3(2, 0, -2)).mode = "ramp")
	return true

## The `[heights]` rows of a map file, northernmost first.
func _heights_of(text: String) -> Array:
	var rows := []
	for line in text.get_slice("[heights]
rows = [
", 1).split("
"):
		if not line.begins_with("  ["):
			break
		rows.append(JSON.parse_string(line.strip_edges().trim_suffix(",")).map(func(v: float) -> int: return int(v)))
	return rows

## A model must exist and stay close to the tiles its definition covers.
func _models() -> bool:
	var check: Script = load(DIR + "model_check.gd")
	if check == null:
		_failures.append("no model check")
		return false
	var ok: String = check.problem("slag_heap.tscn", 2, 2)
	if not ok.is_empty():
		_failures.append("the slag heap fits 2x2: %s" % ok)
	if not check.problem("slag_heap.tscn", 1, 1).contains("sticks out"):
		_failures.append("a 2x2 model passed as 1x1")
	if not check.problem("nothing.tscn", 1, 1).contains("missing"):
		_failures.append("a missing model passed")
	return true

## A square is failed for each thing it has too much of, and not for being exactly at a limit.
func _budgets() -> bool:
	var check: Script = load(DIR + "square_check.gd")
	if check == null:
		_failures.append("no square check")
		return false
	var full: Dictionary = {"objects": check.MAX_OBJECTS, "lights": check.MAX_LIGHTS, "triangles": check.MAX_TRIANGLES}
	if not check.problems("0_0.toml", full).is_empty():
		_failures.append("a square at its limits failed")
	var over: PackedStringArray = check.problems("0_0.toml", {"objects": 1, "lights": check.MAX_LIGHTS + 1, "triangles": check.MAX_TRIANGLES + 1})
	if over.size() != 2 or not over[0].contains("lights") or not over[1].contains("triangles"):
		_failures.append("an overfull square said %s" % [over])
	return true

## What Erase takes and what it leaves, before any mouse is involved.
func _erase() -> bool:
	var ops: Script = load(DIR + "palette/ops.gd")
	var root := _area()
	var spawn := _add(root, "map_player_spawn", "Spawn", Vector3(0.5, 0, -0.5))
	var big := _add(root, "map_object", "Big", Vector3(4.5, 0, -4.5))  # 2x1, anchor tile (4, 4)
	big.key = "big"
	var wall_n := _add(root, "map_object", "WallN", Vector3(1.5, 0, -1.5))  # tile (1, 1), rot 0
	wall_n.key = "wall"
	var wall_e := _add(root, "map_object", "WallE", Vector3(1.5, 0, -1.5))
	wall_e.key = "wall"
	wall_e.rotation_degrees.y = -90.0  # east: rot 3
	var item := _add(root, "map_item_spawn", "Item", Vector3(7.5, 0, -7.5))
	item.key = "item.scrap_steel"
	var ground := _ground(root, "Dirt", "dirt", Vector2i(10, 10), Vector3.ZERO)
	var shape := func(key: String) -> Dictionary:
		return {"size": Vector2i(2, 1) if key == "big" else Vector2i.ONE, "wall": key == "wall"}
	# A rectangle takes every piece it touches, including the far tile of a big one, and nothing else.
	var all: Array = ops.erasable_in(root, Rect2i(0, 0, 10, 10), shape)
	if all.size() != 4 or spawn in all or ground in all or root in all:
		_failures.append("whole-map erase took %d nodes" % all.size())
	var touching: Array = ops.erasable_in(root, Rect2i(5, 4, 1, 1), shape)
	if touching != [big]:
		_failures.append("far tile of a big piece: %s" % [touching])
	if not ops.erasable_in(root, Rect2i(5, 5, 2, 2), shape).is_empty():
		_failures.append("empty rectangle took something")
	# Boxes: a wall is a thin slab on its north edge, a big piece fills its footprint.
	var bounds := func(node: Node3D) -> AABB:
		if node.key == "wall":
			return AABB(Vector3(-0.5, 0.0, -0.6), Vector3(1.0, 1.0, 0.2))
		return AABB(Vector3(-0.5, 0.0, -0.5), Vector3(2.0, 1.0, 1.0))
	var down := Vector3.DOWN
	if ops.erasable_along(root, Vector3(1.5, 5, -1.95), down, shape, bounds) != wall_n:
		_failures.append("ray at the north edge")
	if ops.erasable_along(root, Vector3(1.95, 5, -1.5), down, shape, bounds) != wall_e:
		_failures.append("ray at the east edge")
	if ops.erasable_along(root, Vector3(1.5, 5, -1.5), down, shape, bounds) != null:
		_failures.append("ray through the middle of a tile with only walls took something")
	if ops.erasable_along(root, Vector3(5.5, 5, -4.5), down, shape, bounds) != big:
		_failures.append("ray at a big piece's far tile")
	var near := _add(root, "map_object", "Near", Vector3(7.5, 0, -4.5))
	near.key = "big"
	if ops.erasable_along(root, Vector3(12, 0.5, -4.5), Vector3.LEFT, shape, bounds) != near:
		_failures.append("ray did not take the nearer of two pieces")
	root.remove_child(near)
	near.free()
	# A box for a piece with no model: one tile.
	var bare := Node3D.new()
	if ops.local_bounds(bare).size.x < 1.0:
		_failures.append("no-model box too small")
	bare.free()
	# Turned big piece: rot 1 turns east-footprint to north.
	big.rotation_degrees.y = 90.0
	if ops.erasable_in(root, Rect2i(4, 5, 1, 1), shape) != [big]:
		_failures.append("turned footprint")
	# Anything inside an instanced scene belongs to that scene.
	var inner := Node3D.new()
	root.add_child(inner)
	inner.owner = root
	var owned := _add(inner, "map_object", "Owned", Vector3(8.5, 0, -8.5))
	owned.key = "wall"
	owned.owner = inner
	if owned in ops.erasable_in(root, Rect2i(0, 0, 10, 10), shape):
		_failures.append("took a piece owned by an instanced scene")
	return true

## The palette toolbar: every mode has exactly one button.
func _toolbar() -> bool:
	var dock: Script = load(DIR + "palette/dock.gd")
	var modes := {}
	for tool: Dictionary in dock.TOOLS:
		modes[tool.mode] = true
	if modes.size() != dock.TOOLS.size() or modes.size() != dock.Mode.size():
		_failures.append("toolbar modes repeat or are missing")
	return true

## What the palette places, before any mouse is involved.
func _palette(exporter: Script) -> bool:
	var ops: Script = load(DIR + "palette/ops.gd")
	if ops == null:
		_failures.append("no palette")
		return false
	# Tile (2, 3) covers x 2..3 and z -4..-3; north is -z.
	var edges := [Vector3(2.5, 0, -3.9), Vector3(2.1, 0, -3.5), Vector3(2.5, 0, -3.1), Vector3(2.9, 0, -3.5)]
	for rot in 4:
		if ops.edge_at(edges[rot]) != rot:
			_failures.append("edge %d read as %d" % [rot, ops.edge_at(edges[rot])])
	var along_north: Array = ops.wall_run(edges[0], Vector3(5.5, 0, -9.5))
	if along_north != [_at(2, 3, 0), _at(3, 3, 0), _at(4, 3, 0), _at(5, 3, 0)]:
		_failures.append("north wall run: %s" % [along_north])
	var along_west: Array = ops.wall_run(edges[1], Vector3(7.5, 0, -1.5))
	if along_west != [_at(2, 3, 1), _at(2, 2, 1), _at(2, 1, 1)]:
		_failures.append("west wall run: %s" % [along_west])
	if ops.rect(Vector3(5.2, 0, -1.5), Vector3(2.7, 0, -4.1)) != Rect2i(2, 1, 4, 4):
		_failures.append("rect: %s" % ops.rect(Vector3(5.2, 0, -1.5), Vector3(2.7, 0, -4.1)))

	var root := _area()
	var ground: Node3D = ops.new_ground("grass", Rect2i(0, 0, 8, 8))
	root.add_child(ground)
	var folder := Node3D.new()
	root.add_child(folder)
	var first: Array = ops.new_objects(root, "object.chain_fence", [_at(2, 3, 1)])
	for node: Node3D in first:
		folder.add_child(node)
	# The same spot again adds nothing; another turn or tile does. A repeat within one drag is dropped too.
	var again: Array = ops.new_objects(root, "object.chain_fence",
		[_at(2, 3, 1), _at(2, 3, 0), _at(2, 3, 0), _at(3, 3, 1)])
	if first.size() != 1 or again.size() != 2:
		_failures.append("duplicates: %d then %d" % [first.size(), again.size()])
	for node: Node3D in again:
		folder.add_child(node)
	var result: Dictionary = exporter.export_areas([root])
	var written: String = result.files.get("0_0.toml", "")
	if not result.errors.is_empty() or written.count("[[object]]") != 3 \
			or not written.contains("x = 2\ny = 3\nrot = 1"):
		_failures.append("placed pieces export wrongly: %s %s" % [result.errors, written.right(200)])
	root.free()
	return true

## Capturing objects into a template and stamping it turned, before any mouse is involved.
func _templates() -> bool:
	var ops: Script = load(DIR + "palette/ops.gd")
	var templates: Script = load(DIR + "palette/templates.gd")
	var objects := [
		{"key": "object.a", "tile": Vector2i(10, 20), "rot": 0},
		{"key": "object.b", "tile": Vector2i(12, 21), "rot": 1},
		{"key": "object.c", "tile": Vector2i(30, 30), "rot": 0},
	]
	var made: Dictionary = templates.capture(objects, Rect2i(10, 20, 4, 3), "Test yard")
	if made.objects.size() != 2 or made.size != [4, 3]:
		_failures.append("capture kept the wrong objects: %s" % [made])
		return true
	var same: Array = templates.placements(made, Vector2i(100, 100))
	if same[0] != {"key": "object.a", "tile": Vector2i(100, 100), "rot": 0} \
			or same[1] != {"key": "object.b", "tile": Vector2i(102, 101), "rot": 1}:
		_failures.append("unturned placement: %s" % [same])
	var turned: Array = templates.placements(made, Vector2i(100, 100), 1)
	if turned[1] != {"key": "object.b", "tile": Vector2i(99, 102), "rot": 2}:
		_failures.append("turned placement: %s" % [turned[1]])
	if templates.placements(made, Vector2i(100, 100), 4) != same:
		_failures.append("four turns are not none")
	var wanted := [{"name": "Near", "rect": [10, 20, 4, 3]}, {"name": "Empty", "rect": [50, 50, 2, 2]}]
	var all: Array = templates.capture_all(objects, wanted)
	if all.size() != 1 or all[0].name != "Near" or all[0].objects.size() != 2:
		_failures.append("capture_all: %s" % [all])
	# Rename and remove work on real files, so use a name nobody else will.
	var probe := {"name": "Zz probe", "size": [1, 1], "objects": [{"key": "object.a", "dx": 0, "dy": 0, "rot": 0}]}
	if templates.save(probe):
		if not templates.rename("Zz probe", "Zz probe two") or not FileAccess.file_exists(templates.DIR + "zz_probe_two.json") \
				or FileAccess.file_exists(templates.DIR + "zz_probe.json"):
			_failures.append("rename did not move the file")
		if templates.rename("Zz probe", "Zz other") or templates.rename("Zz probe two", ""):
			_failures.append("rename accepted a missing template or an empty name")
		if not templates.remove("Zz probe two") or templates.remove("Zz probe two"):
			_failures.append("remove")
		for left in ["zz_probe", "zz_probe_two"]:
			DirAccess.remove_absolute(templates.DIR + left + ".json")
	else:
		_failures.append("could not save the probe template")
	var root := _area()
	var folder := Node3D.new()
	root.add_child(folder)
	for node: Node3D in ops.new_placed(root, [{"key": "object.chain_fence", "tile": Vector2i(2, 3), "rot": 1}]):
		folder.add_child(node)
	var listed: Array = ops.objects_in(root)
	root.free()
	if listed != [{"key": "object.chain_fence", "tile": Vector2i(2, 3), "rot": 1}]:
		_failures.append("objects_in: %s" % [listed])
	return true

func _hierarchy() -> bool:
	var hierarchy: Script = load(DIR + "palette/hierarchy.gd")
	var ops: Script = load(DIR + "palette/ops.gd")
	if hierarchy.group_of("ground") != "Terrain" or hierarchy.group_of("npc_spawn") != "NPCs" \
			or hierarchy.group_of("item_spawn") != "Spawns" or hierarchy.group_of("waypoint") != "Navigation" \
			or hierarchy.group_of("object", "walls") != "Buildings" or hierarchy.group_of("object", "tech", true) != "Interactables" \
			or hierarchy.group_of("object", "") != "Props":
		_failures.append("group_of")
	var root := _area()
	_ground(root, "Dirt", "dirt", Vector2i(3, 2), Vector3.ZERO)
	_add(root, "map_waypoint", "Gate", Vector3(1, 0, -1))
	for node: Node3D in ops.new_placed(root, [{"key": "object.chain_fence", "tile": Vector2i(2, 3), "rot": 0},
			{"key": "object.bench", "tile": Vector2i(4, 4), "rot": 0}, {"key": "object.unknown", "tile": Vector2i(5, 5), "rot": 0}]):
		root.add_child(node)
	var describe := func(key: String) -> Dictionary:
		match key:
			"object.chain_fence":
				return {"name": "Chain fence", "category": "fences"}
			"object.bench":
				return {"name": "Workbench", "category": "tech", "interactable": true}
		return {}
	var entries: Array = hierarchy.collect(root, describe)
	var all: Array = hierarchy.build(entries)
	var names: Array = all.map(func(g: Dictionary) -> String: return g.group)
	if entries.size() != 5 or names != ["Terrain", "Buildings", "Props", "Interactables", "Navigation"]:
		_failures.append("collect/build groups: %s from %d entries" % [names, entries.size()])
	var found: Array = hierarchy.build(entries, "WORK bench")
	if found.size() != 1 or found[0].group != "Interactables" or found[0].entries[0].tile != Vector2i(4, 4):
		_failures.append("filter: %s" % [found])
	if not hierarchy.build(entries, "nothing like this").is_empty():
		_failures.append("filter should match nothing")
	if hierarchy.build(entries, "", ["Terrain", "Props"]).size() != 3:
		_failures.append("hidden groups")
	root.free()
	return true

## A loose object comes out as its tile plus how it is drawn there.
func _loose_object(exporter: Script) -> void:
	var root := Node3D.new()
	var o := _add(root, "map_object", "Loose", Vector3.ZERO)
	o.key = "object.grass_tuft"
	o.loose = true
	o.transform = Transform3D(Basis(Vector3.UP, deg_to_rad(113.0)).scaled(Vector3.ONE * 1.2), Vector3(3.8, 0, -5.3))
	var found := {"objects": [], "errors": [], "plane": 0}
	exporter._add_standing(o, o.get_script(), o.transform, found)
	var want := {"key": "object.grass_tuft", "tile": Vector2i(3, 5), "rot": 1, "plane": 0,
		"nudge": Vector2i(30, -20), "yaw": 23, "scale": 120}
	if not found.errors.is_empty() or found.objects != [want]:
		_failures.append("a loose object exported as %s %s" % [found.objects, found.errors])
	root.free()

func _at(x: int, y: int, rot: int) -> Dictionary:
	return {"tile": Vector2i(x, y), "rot": rot}

func _bad_scenes(exporter: Script) -> bool:
	_loose_object(exporter)
	_expect_error(exporter, "Nudged", "off the tile grid", func(root: Node3D) -> void:
		var o := _add(root, "map_object", "Nudged", Vector3(1.3, 0, -1.5))
		o.key = "object.slag_heap")
	_expect_error(exporter, "Raised", "off the tile grid", func(root: Node3D) -> void:
		var o := _add(root, "map_object", "Raised", Vector3(1.5, 1.0, -1.5))
		o.key = "object.slag_heap")
	_expect_error(exporter, "Skewed", "quarter turns", func(root: Node3D) -> void:
		var o := _add(root, "map_object", "Skewed", Vector3(1.5, 0, -1.5))
		o.key = "object.slag_heap"
		o.rotation_degrees.y = 45.0)
	_expect_error(exporter, "Tilted", "quarter turns", func(root: Node3D) -> void:
		var o := _add(root, "map_object", "Tilted", Vector3(1.5, 0, -1.5))
		o.key = "object.slag_heap"
		o.rotation_degrees.x = 90.0)
	_expect_error(exporter, "Stretched", "scaled", func(root: Node3D) -> void:
		var o := _add(root, "map_object", "Stretched", Vector3(1.5, 0, -1.5))
		o.key = "object.slag_heap"
		o.scale = Vector3(2, 1, 1))
	_expect_error(exporter, "Nameless", "no content key", func(root: Node3D) -> void:
		_add(root, "map_object", "Nameless", Vector3(1.5, 0, -1.5)))
	_expect_error(exporter, "Turned", "cannot be rotated", func(root: Node3D) -> void:
		var g := _ground(root, "Turned", "dirt", Vector2i(1, 1), Vector3(0, 0, 0))
		g.rotation_degrees.y = 90.0)
	_expect_error(exporter, "Second", "second player spawn", func(root: Node3D) -> void:
		_add(root, "map_player_spawn", "First", Vector3(0.5, 0, -0.5))
		_add(root, "map_player_spawn", "Second", Vector3(1.5, 0, -0.5)))
	return true

func _expect_error(exporter: Script, node_name: String, message: String, build: Callable) -> void:
	var root := _area()
	_ground(root, "Floor", "dirt", Vector2i(4, 4), Vector3(0, 0, 0))
	build.call(root)
	var errors: PackedStringArray = exporter.export_areas([root]).errors
	if errors.size() != 1 or not errors[0].contains(node_name) or not errors[0].contains(message):
		_failures.append("%s: expected one '%s' error, got %s" % [node_name, message, errors])
	root.free()

func _area() -> Node3D:
	var root: Node3D = load(DIR + "nodes/map_area.gd").new()
	root.area = "yard"
	return root

func _add(parent: Node, script: String, node_name: String, at: Vector3) -> Node3D:
	var node: Node3D = load(DIR + "nodes/%s.gd" % script).new()
	node.name = node_name
	node.position = at
	parent.add_child(node)
	return node

func _ground(parent: Node, node_name: String, surface: String, size: Vector2i, at: Vector3) -> Node3D:
	var node := _add(parent, "map_ground", node_name, at)
	node.surface = surface
	node.size = size
	return node
