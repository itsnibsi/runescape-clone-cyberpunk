## Turns area scenes into `content/maps/<area>.toml`. It only records what is placed; the Rust side
## (`shared::map`) works out collision and checks the content keys.

const MapArea := preload("res://addons/map_export/nodes/map_area.gd")
const MapGround := preload("res://addons/map_export/nodes/map_ground.gd")
const MapObject := preload("res://addons/map_export/nodes/map_object.gd")
const MapNpcSpawn := preload("res://addons/map_export/nodes/map_npc_spawn.gd")
const MapPlayerSpawn := preload("res://addons/map_export/nodes/map_player_spawn.gd")

const AREAS_DIR := "res://areas"
const SURFACES := {"dirt": "d", "gravel": "g", "concrete": "c", "grass": "m", "water": "w"}
const EPSILON := 0.001

## Export every `*.tscn` directly under `res://areas`. With `check`, nothing is written and a missing, differing or
## left-over file is an error. Returns the errors.
static func export_all(check: bool) -> PackedStringArray:
	var errors := PackedStringArray()
	var out_dir := ProjectSettings.globalize_path("res://").path_join("../content/maps").simplify_path()
	var written := {}
	var scenes := Array(DirAccess.get_files_at(AREAS_DIR)).filter(func(f: String) -> bool: return f.ends_with(".tscn"))
	scenes.sort()
	if scenes.is_empty():
		errors.append("no area scenes in %s" % AREAS_DIR)
	for file: String in scenes:
		var path := AREAS_DIR.path_join(file)
		var scene := ResourceLoader.load(path, "", ResourceLoader.CACHE_MODE_REPLACE) as PackedScene
		if scene == null:
			errors.append("%s: cannot load" % path)
			continue
		var root := scene.instantiate()
		var result := export_area(root)
		if root.get_script() == MapArea and root.area != file.get_basename():
			result.errors.append("the area name must be the file name, %s" % file.get_basename())
		root.free()
		for error: String in result.errors:
			errors.append("%s: %s" % [path, error])
		var target := out_dir.path_join(file.get_basename() + ".toml")
		written[target.get_file()] = true
		if not result.errors.is_empty():
			continue
		if check:
			if not FileAccess.file_exists(target) or FileAccess.get_file_as_string(target) != result.text:
				errors.append("%s is out of date: export the maps" % target)
		else:
			DirAccess.make_dir_recursive_absolute(out_dir)
			var out := FileAccess.open(target, FileAccess.WRITE)
			if out == null:
				errors.append("%s: cannot write (%s)" % [target, error_string(FileAccess.get_open_error())])
			else:
				out.store_string(result.text)
	if DirAccess.dir_exists_absolute(out_dir):
		for file in DirAccess.get_files_at(out_dir):
			if file.ends_with(".toml") and not written.has(file):
				errors.append("content/maps/%s has no area scene: delete it" % file)
	return errors

## One area as `{"text": String, "errors": PackedStringArray}`. The text is only meaningful without errors.
static func export_area(root: Node) -> Dictionary:
	var found := {"errors": PackedStringArray(), "ground": {}, "objects": [], "npcs": [], "spawn": null}
	if root.get_script() != MapArea:
		found.errors.append("the root node must be a map area")
		return {"text": "", "errors": found.errors}
	if not root.transform.is_equal_approx(Transform3D.IDENTITY):
		found.errors.append("%s: the area root must stay at the origin" % root.name)
	for child in root.get_children():
		_visit(child, Transform3D.IDENTITY, found)
	if found.ground.is_empty():
		found.errors.append("the area has no ground")
	return {"text": _write(root.area, found) if found.errors.is_empty() else "", "errors": found.errors}

static func _visit(node: Node, parent: Transform3D, found: Dictionary) -> void:
	var here := parent
	if node is Node3D:
		here = parent * (node as Node3D).transform
	var script: Variant = node.get_script()
	if script == MapGround:
		_add_ground(node, here, found)
	elif script == MapObject or script == MapNpcSpawn or script == MapPlayerSpawn:
		_add_standing(node, script, here, found)
	for child in node.get_children():
		_visit(child, here, found)

static func _add_ground(node: Node, at: Transform3D, found: Dictionary) -> void:
	if not at.basis.is_equal_approx(Basis.IDENTITY):
		found.errors.append("%s: ground cannot be rotated or scaled" % node.name)
		return
	if not (_whole(at.origin.x) and _whole(at.origin.z) and absf(at.origin.y) < EPSILON):
		found.errors.append("%s: off the tile grid at %s" % [node.name, at.origin])
		return
	if not SURFACES.has(node.surface):
		found.errors.append("%s: unknown surface '%s'" % [node.name, node.surface])
		return
	var corner := Vector2i(roundi(at.origin.x), roundi(-at.origin.z))
	for x in node.size.x:
		for y in node.size.y:
			found.ground[corner + Vector2i(x, y)] = SURFACES[node.surface]

static func _add_standing(node: Node, script: Variant, at: Transform3D, found: Dictionary) -> void:
	if not at.basis.get_scale().is_equal_approx(Vector3.ONE):
		found.errors.append("%s: must not be scaled or mirrored" % node.name)
		return
	var turns := atan2(-at.basis.x.z, at.basis.x.x) / (PI / 2.0)
	if not (at.basis.y.is_equal_approx(Vector3.UP) and _whole(turns)):
		found.errors.append("%s: only quarter turns about the vertical are allowed" % node.name)
		return
	if not (_whole(at.origin.x - 0.5) and _whole(at.origin.z - 0.5) and absf(at.origin.y) < EPSILON):
		found.errors.append("%s: off the tile grid at %s" % [node.name, at.origin])
		return
	var tile := Vector2i(floori(at.origin.x), floori(-at.origin.z))
	if script == MapPlayerSpawn:
		if found.spawn != null:
			found.errors.append("%s: a second player spawn" % node.name)
		found.spawn = tile
		return
	if node.key.is_empty():
		found.errors.append("%s: no content key" % node.name)
		return
	var entry := {"key": node.key, "tile": tile, "rot": posmod(roundi(turns), 4)}
	(found.objects if script == MapObject else found.npcs).append(entry)

static func _whole(value: float) -> bool:
	return absf(value - roundf(value)) < EPSILON

## South to north, then west to east, so the same scene always gives the same bytes.
static func _before(a: Dictionary, b: Dictionary) -> bool:
	return [a.tile.y, a.tile.x, a.key, a.rot] < [b.tile.y, b.tile.x, b.key, b.rot]

static func _write(area: String, found: Dictionary) -> String:
	var lines := PackedStringArray([
		"# Generated from the Godot scene of the same name. Do not edit.",
		"version = 1",
		"area = \"%s\"" % area.c_escape()])
	if found.spawn != null:
		lines.append("spawn = { x = %d, y = %d }" % [found.spawn.x, found.spawn.y])

	var low: Vector2i = found.ground.keys()[0]
	var high := low
	for tile: Vector2i in found.ground:
		low = low.min(tile)
		high = high.max(tile)
	lines.append_array(["", "[ground]", "x = %d" % low.x, "y = %d" % low.y, "rows = ["])
	for y in range(high.y, low.y - 1, -1):
		var row := ""
		for x in range(low.x, high.x + 1):
			row += found.ground.get(Vector2i(x, y), ".")
		lines.append("  \"%s\"," % row)
	lines.append("]")

	for table: Array in [["object", found.objects], ["npc", found.npcs]]:
		var entries: Array = table[1]
		entries.sort_custom(_before)
		for entry: Dictionary in entries:
			lines.append_array(["", "[[%s]]" % table[0], "key = \"%s\"" % entry.key.c_escape(),
				"x = %d" % entry.tile.x, "y = %d" % entry.tile.y])
			if table[0] == "object":
				lines.append("rot = %d" % entry.rot)
	return "\n".join(lines) + "\n"
