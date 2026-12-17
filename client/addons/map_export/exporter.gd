## Turns area scenes into one `content/maps/<sx>_<sy>.toml` per map square and level (`<sx>_<sy>.L<level>.toml` off the
## ground). It only records what is placed; the Rust
## side (`shared::map`) works out collision and checks the content keys.

const MapArea := preload("res://addons/map_export/nodes/map_area.gd")
const MapGround := preload("res://addons/map_export/nodes/map_ground.gd")
const MapPaint := preload("res://addons/map_export/nodes/map_paint.gd")
const MapObject := preload("res://addons/map_export/nodes/map_object.gd")
const MapNpcSpawn := preload("res://addons/map_export/nodes/map_npc_spawn.gd")
const MapPlayerSpawn := preload("res://addons/map_export/nodes/map_player_spawn.gd")
const MapWaypoint := preload("res://addons/map_export/nodes/map_waypoint.gd")
const MapItemSpawn := preload("res://addons/map_export/nodes/map_item_spawn.gd")
const MapLevel := preload("res://addons/map_export/nodes/map_level.gd")
const MapHill := preload("res://addons/map_export/nodes/map_hill.gd")
const MapRelief := preload("res://addons/map_export/nodes/map_relief.gd")
## Metres in one step of height, as `shared::map` reads them.
const HEIGHT_STEP := 0.25

const AREAS_DIR := "res://areas"
const Surfaces := preload("res://scripts/surfaces.gd")
const EPSILON := 0.001
const SQUARE := 64

## Every `*.tscn` under `res://areas` and its folders (one folder per region), sorted.
static func area_files(dir := AREAS_DIR) -> PackedStringArray:
	var found := PackedStringArray()
	for file in DirAccess.get_files_at(dir):
		if file.ends_with(".tscn"):
			found.append(dir.path_join(file))
	for sub in DirAccess.get_directories_at(dir):
		found.append_array(area_files(dir.path_join(sub)))
	found.sort()
	return found

## Export every area scene under `res://areas`. With `check`, nothing is written and a missing, differing or
## left-over file is an error. Returns the errors.
static func export_all(check: bool) -> PackedStringArray:
	var errors := PackedStringArray()
	var out_dir := ProjectSettings.globalize_path("res://").path_join("../content/maps").simplify_path()
	var files := area_files()
	if files.is_empty():
		errors.append("no area scenes in %s" % AREAS_DIR)
	var roots: Array = []
	var names := {}
	for path: String in files:
		var file := path.get_file()
		if names.has(file):
			errors.append("%s: another area has this name (%s)" % [path, names[file]])
		names[file] = path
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
		# Leave a file alone when nothing in it changed, so file watchers and timestamps stay quiet.
		if FileAccess.file_exists(target) and FileAccess.get_file_as_string(target) == result.files[file]:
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
	var found := {"errors": PackedStringArray(), "ground": {}, "objects": [], "npcs": [], "items": [], "spawn": null,
		"plane": 0, "hills": {}, "shapes": [], "reliefs": []}
	for root: Node in roots:
		if root.get_script() != MapArea:
			found.errors.append("%s: the root node must be a map area" % root.name)
			continue
		if not root.transform.is_equal_approx(Transform3D.IDENTITY):
			found.errors.append("%s: the area root must stay at the origin" % root.name)
		# Later nodes paint over earlier ones within an area; two areas may not claim the same tile.
		var others: Dictionary = found.ground
		found.ground = {}
		found.plane = root.plane
		for child in root.get_children():
			_visit(child, Transform3D.IDENTITY, found)
		for tile: Vector3i in found.ground:
			if others.has(tile):
				found.errors.append("%s: ground overlaps another area at %s" % [root.area, Vector2i(tile.x, tile.y)])
				break
		others.merge(found.ground)
		found.ground = others
	if found.ground.is_empty():
		found.errors.append("there is no ground")
	_shape(found)
	return {"files": _write(found) if found.errors.is_empty() else {}, "errors": found.errors}

static func _visit(node: Node, parent: Transform3D, found: Dictionary) -> void:
	var here := parent
	var script: Variant = node.get_script()
	if script == MapLevel:
		_visit_level(node, parent, found)
		return
	if node is Node3D:
		here = parent * (node as Node3D).transform
	if script == MapGround:
		_add_ground(node, here, found)
	elif script == MapPaint:
		_add_paint(node, here, found)
	elif script == MapHill:
		_add_hill(node, here, found)
	elif script == MapRelief:
		found.reliefs.append({"node": node, "at": Vector2i(roundi(here.origin.x), roundi(-here.origin.z))})
	elif script == MapObject or script == MapNpcSpawn or script == MapPlayerSpawn or script == MapItemSpawn:
		_add_standing(node, script, here, found)
	elif script == MapWaypoint and (node.get_parent() == null or node.get_parent().get_script() != MapNpcSpawn):
		found.errors.append("%s: a route stop belongs under an NPC" % node.name)
	for child in node.get_children():
		_visit(child, here, found)

## A level inside an area: raised (or lowered) by whole storeys and otherwise untouched; what is under it is on its level.
static func _visit_level(node: Node3D, parent: Transform3D, found: Dictionary) -> void:
	var at := parent * node.transform
	if not at.basis.is_equal_approx(Basis.IDENTITY) or absf(at.origin.x) > EPSILON or absf(at.origin.z) > EPSILON:
		found.errors.append("%s: a level node may only be raised or lowered" % node.name)
		return
	var outer: int = found.plane
	found.plane = node.plane
	var flat := Transform3D(Basis.IDENTITY, Vector3.ZERO)
	for child in node.get_children():
		_visit(child, flat, found)
	found.plane = outer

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
	var corner := Vector3i(roundi(at.origin.x), roundi(-at.origin.z), found.plane)
	for x in node.size.x:
		for y in node.size.y:
			found.ground[corner + Vector3i(x, y, 0)] = Surfaces.ALL[node.surface].letter

## Painted ground: a letter a tile, rows north to south, from the node on the south-west corner.
static func _add_paint(node: Node, at: Transform3D, found: Dictionary) -> void:
	if not at.basis.is_equal_approx(Basis.IDENTITY):
		found.errors.append("%s: ground cannot be rotated or scaled" % node.name)
		return
	if not (_whole(at.origin.x) and _whole(at.origin.z) and absf(at.origin.y) < EPSILON):
		found.errors.append("%s: off the tile grid at %s" % [node.name, at.origin])
		return
	var letters := ""
	for surface: String in Surfaces.ALL:
		letters += Surfaces.ALL[surface].letter
	var west := roundi(at.origin.x)
	var north: int = roundi(-at.origin.z) + node.rows.size() - 1
	for row in node.rows.size():
		var line: String = node.rows[row]
		for column in line.length():
			if line[column] == ".":
				continue
			if not letters.contains(line[column]):
				found.errors.append("%s: unknown surface letter '%s'" % [node.name, line[column]])
				return
			found.ground[Vector3i(west + column, north - row, found.plane)] = line[column]

static func _add_hill(node: Node3D, at: Transform3D, found: Dictionary) -> void:
	var problem := ""
	if not (_whole(at.origin.x) and _whole(at.origin.z) and absf(at.origin.y) < EPSILON):
		problem = "off the tile grid at %s" % at.origin
	elif not at.basis.is_equal_approx(Basis.IDENTITY):
		problem = "ground shapes cannot be rotated or scaled"
	elif found.plane != 0:
		problem = "only the ground level has hills"
	elif node.size == Vector2i.ZERO and node.mode == "ramp":
		problem = "a ramp needs a size"
	elif node.size == Vector2i.ZERO and (node.radius <= node.top or node.top < 0.0):
		problem = "the radius must be wider than the top"
	elif node.size != Vector2i.ZERO and (node.size.x < 1 or node.size.y < 1 or node.skirt < 0.0):
		problem = "a rectangle needs a size of at least one tile each way and no negative skirt"
	if not problem.is_empty():
		found.errors.append("%s: %s" % [node.name, problem])
		return
	found.shapes.append({"node": node, "at": Vector2i(roundi(at.origin.x), roundi(-at.origin.z))})

## Work out the corner heights in metres: every hill summed, then flattening and ramps over them in scene order.
static func _shape(found: Dictionary) -> void:
	for raising: bool in [true, false]:
		for shape: Dictionary in found.shapes:
			if (shape.node.mode == "raise") == raising:
				_apply(shape.node, shape.at, found.hills)
	for relief: Dictionary in found.get("reliefs", []):
		var heights: PackedInt32Array = relief.node.heights
		for i in heights.size():
			if heights[i] <= 0:
				continue
			var corner: Vector2i = relief.at + Vector2i(i % int(relief.node.width), i / int(relief.node.width))
			found.hills[corner] = maxf(found.hills.get(corner, 0.0), heights[i] * HEIGHT_STEP)

static func _apply(node: Node3D, at: Vector2i, hills: Dictionary) -> void:
	var circle: bool = node.size == Vector2i.ZERO
	var reach := ceili(node.radius if circle else node.skirt)
	var first := at - Vector2i(reach, reach)
	var last: Vector2i = at + Vector2i(reach, reach) + node.size
	for x in range(first.x, last.x + 1):
		for y in range(first.y, last.y + 1):
			# How much of the shape's effect this corner takes, from 0 to 1.
			var part := 0.0
			if circle:
				var out := Vector2(x - at.x, y - at.y).length()
				part = clampf((node.radius - out) / (node.radius - node.top), 0.0, 1.0)
			else:
				var out := Vector2(maxi(maxi(at.x - x, x - at.x - node.size.x), 0),
					maxi(maxi(at.y - y, y - at.y - node.size.y), 0)).length()
				if out == 0.0:
					part = 1.0
				elif out < node.skirt:
					part = 1.0 - out / node.skirt
			if part <= 0.0:
				continue
			var corner := Vector2i(x, y)
			var before: float = hills.get(corner, 0.0)
			var height: float = node.height
			if node.mode == "ramp":
				var run: float = (x - at.x) / float(node.size.x) if node.along == "east" else (y - at.y) / float(node.size.y)
				height = lerpf(node.height, node.end_height, clampf(run, 0.0, 1.0))
			hills[corner] = before + height * part if node.mode == "raise" else lerpf(before, height, part)

## An object drawn freely: the tile under it owns it, and the rest is how it is drawn there.
static func _add_loose(node: Node, at: Transform3D, found: Dictionary) -> void:
	var size := at.basis.get_scale()
	if size.x <= 0.0 or not (is_equal_approx(size.x, size.y) and is_equal_approx(size.x, size.z)):
		found.errors.append("%s: must be scaled the same in every direction, and not mirrored" % node.name)
		return
	if not at.basis.y.normalized().is_equal_approx(Vector3.UP) or absf(at.origin.y) >= EPSILON:
		found.errors.append("%s: a loose object may turn about the vertical and slide over the ground, nothing else" % node.name)
		return
	if node.key.is_empty():
		found.errors.append("%s: no content key" % node.name)
		return
	var degrees := rad_to_deg(atan2(-at.basis.x.z, at.basis.x.x))
	var turns := roundi(degrees / 90.0)
	var tile := Vector2i(floori(at.origin.x), floori(-at.origin.z))
	found.objects.append({"key": node.key, "tile": tile, "rot": posmod(turns, 4), "plane": found.plane,
		"nudge": Vector2i(roundi((at.origin.x - tile.x - 0.5) * 100.0), roundi((-at.origin.z - tile.y - 0.5) * 100.0)),
		"yaw": roundi(degrees - turns * 90.0), "scale": roundi(size.x * 100.0)})

static func _add_standing(node: Node, script: Variant, at: Transform3D, found: Dictionary) -> void:
	if script == MapObject and node.loose:
		_add_loose(node, at, found)
		return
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
		if found.plane != 0:
			found.errors.append("%s: the player spawn must be on the ground level" % node.name)
			return
		if found.spawn != null:
			found.errors.append("%s: a second player spawn" % node.name)
		found.spawn = tile
		return
	if node.key.is_empty():
		found.errors.append("%s: no content key" % node.name)
		return
	var entry := {"key": node.key, "tile": tile, "rot": posmod(roundi(turns), 4), "plane": found.plane}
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

## `(sx, sy, plane)` of an entry or a ground tile.
static func _key_of(tile: Vector2i, plane: int) -> Vector3i:
	var square := _square_of(tile)
	return Vector3i(square.x, square.y, plane)

## The map file of a square on a level; matches `shared::map::file_name_of`.
static func file_name(square: Vector3i) -> String:
	if square.z == 0:
		return "%d_%d.toml" % [square.x, square.y]
	return "%d_%d.L%d.toml" % [square.x, square.y, square.z]

## The `[heights]` table of the square whose south-west corner is `corner`, or nothing for a flat one.
static func _heights(hills: Dictionary, corner: Vector3i) -> PackedStringArray:
	var rows := PackedStringArray()
	var any := false
	for y in range(SQUARE - 1, -1, -1):
		var row := PackedStringArray()
		for x in SQUARE:
			var steps := roundi(hills.get(Vector2i(corner.x + x, corner.y + y), 0.0) / HEIGHT_STEP)
			any = any or steps != 0
			row.append(str(steps))
		rows.append("  [%s]," % ",".join(row))
	if not any:
		return PackedStringArray()
	var table := PackedStringArray(["", "[heights]", "rows = ["])
	table.append_array(rows)
	table.append("]")
	return table

static func _write(found: Dictionary) -> Dictionary:
	found.objects.sort_custom(_before)
	found.npcs.sort_custom(_before)
	found.items.sort_custom(_before)
	var squares := {}
	for tile: Vector3i in found.ground:
		squares[_key_of(Vector2i(tile.x, tile.y), tile.z)] = true
	for entry: Dictionary in found.objects + found.npcs + found.items:
		squares[_key_of(entry.tile, entry.plane)] = true
	if found.spawn != null:
		squares[_key_of(found.spawn, 0)] = true

	var files := {}
	for square: Vector3i in squares:
		var header := "square = { x = %d, y = %d }" % [square.x, square.y]
		if square.z != 0:
			header = "square = { x = %d, y = %d, level = %d }" % [square.x, square.y, square.z]
		var lines := PackedStringArray([
			"# Generated from the area scenes. Do not edit.",
			"version = 2",
			header])
		if found.spawn != null and _key_of(found.spawn, 0) == square:
			lines.append("spawn = { x = %d, y = %d }" % [found.spawn.x, found.spawn.y])
		lines.append_array(["", "[ground]", "rows = ["])
		var corner := Vector3i(square.x * SQUARE, square.y * SQUARE, square.z)
		for y in range(SQUARE - 1, -1, -1):
			var row := ""
			for x in SQUARE:
				row += found.ground.get(corner + Vector3i(x, y, 0), ".")
			lines.append("  \"%s\"," % row)
		lines.append("]")
		if square.z == 0:
			lines.append_array(_heights(found.hills, corner))
		for table: Array in [["object", found.objects], ["npc", found.npcs], ["item", found.items]]:
			for entry: Dictionary in table[1]:
				if _key_of(entry.tile, entry.plane) != square:
					continue
				lines.append_array(["", "[[%s]]" % table[0], "key = \"%s\"" % entry.key.c_escape(),
					"x = %d" % entry.tile.x, "y = %d" % entry.tile.y])
				if table[0] == "object":
					lines.append("rot = %d" % entry.rot)
					var nudge: Vector2i = entry.get("nudge", Vector2i.ZERO)
					if nudge != Vector2i.ZERO:
						lines.append("nudge = [%d, %d]" % [nudge.x, nudge.y])
					if entry.get("yaw", 0) != 0:
						lines.append("yaw = %d" % entry.yaw)
					if entry.get("scale", 100) != 100:
						lines.append("scale = %d" % entry.scale)
					continue
				if table[0] == "item":
					continue
				if entry.wander > 0:
					lines.append("wander = %d" % entry.wander)
				if not entry.route.is_empty():
					lines.append("route = [%s]" % ", ".join(entry.route))
		files[file_name(square)] = "\n".join(lines) + "\n"
	return files
