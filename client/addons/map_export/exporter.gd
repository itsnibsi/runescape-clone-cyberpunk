## Turns area scenes into one `content/maps/<sx>_<sy>.toml` per map square. It only records what is placed; the Rust
## side (`shared::map`) works out collision and checks the content keys.

const MapArea := preload("res://addons/map_export/nodes/map_area.gd")
const MapGround := preload("res://addons/map_export/nodes/map_ground.gd")
const MapObject := preload("res://addons/map_export/nodes/map_object.gd")
const MapNpcSpawn := preload("res://addons/map_export/nodes/map_npc_spawn.gd")
const MapPlayerSpawn := preload("res://addons/map_export/nodes/map_player_spawn.gd")
const MapWaypoint := preload("res://addons/map_export/nodes/map_waypoint.gd")
const MapItemSpawn := preload("res://addons/map_export/nodes/map_item_spawn.gd")

const AREAS_DIR := "res://areas"
const Surfaces := preload("res://scripts/surfaces.gd")
const EPSILON := 0.001
const SQUARE := 64

## Export every `*.tscn` directly under `res://areas`. With `check`, nothing is written and a missing, differing or
## left-over file is an error. Returns the errors.
static func export_all(check: bool) -> PackedStringArray:
	var errors := PackedStringArray()
	var out_dir := ProjectSettings.globalize_path("res://").path_join("../content/maps").simplify_path()
	var files := Array(DirAccess.get_files_at(AREAS_DIR)).filter(func(f: String) -> bool: return f.ends_with(".tscn"))
	files.sort()
	if files.is_empty():
		errors.append("no area scenes in %s" % AREAS_DIR)
	var roots: Array = []
	for file: String in files:
		var path := AREAS_DIR.path_join(file)
		var scene := ResourceLoader.load(path, "", ResourceLoader.CACHE_MODE_REPLACE) as PackedScene
		if scene == null:
			errors.append("%s: cannot load" % path)
			continue
		var root := scene.instantiate()
		if root.get_script() == MapArea and root.area != file.get_basename():
			errors.append("%s: the area name must be the file name, %s" % [path, file.get_basename()])
		roots.append(root)
	var result := export_areas(roots)
	for root: Node in roots:
		root.free()
	errors.append_array(result.errors)
	# A broken scene must not make good files look stale or left over.
	if not errors.is_empty():
		return errors

	if not check:
		DirAccess.make_dir_recursive_absolute(out_dir)
	for file: String in result.files:
		var target := out_dir.path_join(file)
		if check:
			if not FileAccess.file_exists(target) or FileAccess.get_file_as_string(target) != result.files[file]:
				errors.append("content/maps/%s is out of date: export the maps" % file)
			continue
		var out := FileAccess.open(target, FileAccess.WRITE)
		if out == null:
			errors.append("%s: cannot write (%s)" % [target, error_string(FileAccess.get_open_error())])
		else:
			out.store_string(result.files[file])
	if DirAccess.dir_exists_absolute(out_dir):
		for file in DirAccess.get_files_at(out_dir):
			if not file.ends_with(".toml") or result.files.has(file):
				continue
			if check:
				errors.append("content/maps/%s has nothing placed in it: export the maps" % file)
			elif DirAccess.remove_absolute(out_dir.path_join(file)) != OK:
				errors.append("content/maps/%s: cannot delete" % file)
	return errors

## Merge area roots into `{"files": {file name: text}, "errors": PackedStringArray}`.
static func export_areas(roots: Array) -> Dictionary:
	var found := {"errors": PackedStringArray(), "ground": {}, "objects": [], "npcs": [], "items": [], "spawn": null}
	for root: Node in roots:
		if root.get_script() != MapArea:
			found.errors.append("%s: the root node must be a map area" % root.name)
			continue
		if not root.transform.is_equal_approx(Transform3D.IDENTITY):
			found.errors.append("%s: the area root must stay at the origin" % root.name)
		# Later nodes paint over earlier ones within an area; two areas may not claim the same tile.
		var others: Dictionary = found.ground
		found.ground = {}
		for child in root.get_children():
			_visit(child, Transform3D.IDENTITY, found)
		for tile: Vector2i in found.ground:
			if others.has(tile):
				found.errors.append("%s: ground overlaps another area at %s" % [root.area, tile])
				break
		others.merge(found.ground)
		found.ground = others
	if found.ground.is_empty():
		found.errors.append("there is no ground")
	return {"files": _write(found) if found.errors.is_empty() else {}, "errors": found.errors}

static func _visit(node: Node, parent: Transform3D, found: Dictionary) -> void:
	var here := parent
	if node is Node3D:
		here = parent * (node as Node3D).transform
	var script: Variant = node.get_script()
	if script == MapGround:
		_add_ground(node, here, found)
	elif script == MapObject or script == MapNpcSpawn or script == MapPlayerSpawn or script == MapItemSpawn:
		_add_standing(node, script, here, found)
	elif script == MapWaypoint and (node.get_parent() == null or node.get_parent().get_script() != MapNpcSpawn):
		found.errors.append("%s: a route stop belongs under an NPC" % node.name)
	for child in node.get_children():
		_visit(child, here, found)

static func _add_ground(node: Node, at: Transform3D, found: Dictionary) -> void:
	if not at.basis.is_equal_approx(Basis.IDENTITY):
		found.errors.append("%s: ground cannot be rotated or scaled" % node.name)
		return
	if not (_whole(at.origin.x) and _whole(at.origin.z) and absf(at.origin.y) < EPSILON):
		found.errors.append("%s: off the tile grid at %s" % [node.name, at.origin])
		return
	if not Surfaces.ALL.has(node.surface):
		found.errors.append("%s: unknown surface '%s'" % [node.name, node.surface])
		return
	var corner := Vector2i(roundi(at.origin.x), roundi(-at.origin.z))
	for x in node.size.x:
		for y in node.size.y:
			found.ground[corner + Vector2i(x, y)] = Surfaces.ALL[node.surface].letter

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
	if script == MapObject:
		found.objects.append(entry)
		return
	if script == MapItemSpawn:
		found.items.append(entry)
		return
	entry.wander = node.wander
	entry.route = PackedStringArray()
	for child in node.get_children():
		if child.get_script() != MapWaypoint:
			continue
		var stop: Vector3 = (at * (child as Node3D).transform).origin
		if not (_whole(stop.x - 0.5) and _whole(stop.z - 0.5) and absf(stop.y) < EPSILON):
			found.errors.append("%s/%s: off the tile grid at %s" % [node.name, child.name, stop])
			return
		entry.route.append("[%d, %d]" % [floori(stop.x), floori(-stop.z)])
	found.npcs.append(entry)

static func _whole(value: float) -> bool:
	return absf(value - roundf(value)) < EPSILON

## South to north, then west to east, so the same scenes always give the same bytes.
static func _before(a: Dictionary, b: Dictionary) -> bool:
	return [a.tile.y, a.tile.x, a.key, a.rot] < [b.tile.y, b.tile.x, b.key, b.rot]

static func _square_of(tile: Vector2i) -> Vector2i:
	return Vector2i(floori(tile.x / float(SQUARE)), floori(tile.y / float(SQUARE)))

static func _write(found: Dictionary) -> Dictionary:
	found.objects.sort_custom(_before)
	found.npcs.sort_custom(_before)
	found.items.sort_custom(_before)
	var squares := {}
	for tile: Vector2i in found.ground:
		squares[_square_of(tile)] = true
	for entry: Dictionary in found.objects + found.npcs + found.items:
		squares[_square_of(entry.tile)] = true
	if found.spawn != null:
		squares[_square_of(found.spawn)] = true

	var files := {}
	for square: Vector2i in squares:
		var lines := PackedStringArray([
			"# Generated from the area scenes. Do not edit.",
			"version = 2",
			"square = { x = %d, y = %d }" % [square.x, square.y]])
		if found.spawn != null and _square_of(found.spawn) == square:
			lines.append("spawn = { x = %d, y = %d }" % [found.spawn.x, found.spawn.y])
		lines.append_array(["", "[ground]", "rows = ["])
		var corner := square * SQUARE
		for y in range(SQUARE - 1, -1, -1):
			var row := ""
			for x in SQUARE:
				row += found.ground.get(corner + Vector2i(x, y), ".")
			lines.append("  \"%s\"," % row)
		lines.append("]")
		for table: Array in [["object", found.objects], ["npc", found.npcs], ["item", found.items]]:
			for entry: Dictionary in table[1]:
				if _square_of(entry.tile) != square:
					continue
				lines.append_array(["", "[[%s]]" % table[0], "key = \"%s\"" % entry.key.c_escape(),
					"x = %d" % entry.tile.x, "y = %d" % entry.tile.y])
				if table[0] == "object":
					lines.append("rot = %d" % entry.rot)
					continue
				if table[0] == "item":
					continue
				if entry.wander > 0:
					lines.append("wander = %d" % entry.wander)
				if not entry.route.is_empty():
					lines.append("route = [%s]" % ", ".join(entry.route))
		files["%d_%d.toml" % [square.x, square.y]] = "\n".join(lines) + "\n"
	return files
