## Reusable arrangements of placed objects (a cookfire with its benches, a salvage yard corner...), kept as JSON under
## `res://areas/templates/`. No editor classes here, so it is tested headless. Tiles are relative to the arrangement's
## south-west corner; a turn is a quarter turn anticlockwise about the tile it is placed on.

const DIR := "res://areas/templates/"

## What `objects` (`{key, tile, rot}`, as `Ops.objects_in` lists them) inside `rect` make, called `name`.
static func capture(objects: Array, rect: Rect2i, name: String) -> Dictionary:
	var list: Array = []
	for o: Dictionary in objects:
		if rect.has_point(o.tile):
			list.append({"key": o.key, "dx": o.tile.x - rect.position.x, "dy": o.tile.y - rect.position.y, "rot": o.rot})
	list.sort_custom(func(a: Dictionary, b: Dictionary) -> bool:
		return [a.dy, a.dx, a.key, a.rot] < [b.dy, b.dx, b.key, b.rot])
	return {"name": name, "size": [rect.size.x, rect.size.y], "objects": list}

## `{key, tile, rot}` for placing `template` with its corner at `origin`, turned `turns` quarter turns.
static func placements(template: Dictionary, origin: Vector2i, turns := 0) -> Array:
	var out: Array = []
	for o: Dictionary in template.objects:
		var dx: int = o.dx
		var dy: int = o.dy
		for _turn in posmod(turns, 4):
			var held := dx
			dx = -dy
			dy = held
		out.append({"key": o.key, "tile": origin + Vector2i(dx, dy), "rot": posmod(int(o.rot) + turns, 4)})
	return out

## Write a template; false if it has no objects or no usable name.
static func save(template: Dictionary) -> bool:
	var file_name := _file_name(str(template.get("name", "")))
	if file_name.is_empty() or template.get("objects", []).is_empty():
		return false
	DirAccess.make_dir_recursive_absolute(DIR)
	var file := FileAccess.open(DIR + file_name + ".json", FileAccess.WRITE)
	if file == null:
		return false
	file.store_string(JSON.stringify(template, "\t", true) + "\n")
	return true

## Give the template called `from` the name `to`. False if there is none, `to` is unusable, or `to` is taken by another.
static func rename(from: String, to: String) -> bool:
	var source := _file_name(from)
	var target := _file_name(to)
	if source.is_empty() or target.is_empty() or not FileAccess.file_exists(DIR + source + ".json"):
		return false
	if target != source and FileAccess.file_exists(DIR + target + ".json"):
		return false
	var parsed: Variant = JSON.parse_string(FileAccess.get_file_as_string(DIR + source + ".json"))
	if not parsed is Dictionary:
		return false
	parsed.name = to.strip_edges()
	if not save(parsed):
		return false
	if target != source:
		DirAccess.remove_absolute(DIR + source + ".json")
	return true

## Delete the template called `name`. False if there is none.
static func remove(name: String) -> bool:
	var path := DIR + _file_name(name) + ".json"
	return FileAccess.file_exists(path) and DirAccess.remove_absolute(path) == OK

## What `objects` (`{key, tile, rot}`) hold inside each of `wanted` (`{name, rect: [x, y, w, h]}`), as templates; the
## ones that would be empty are left out.
static func capture_all(objects: Array, wanted: Array) -> Array:
	var out: Array = []
	for w: Dictionary in wanted:
		var r: Array = w.rect
		var made := capture(objects, Rect2i(r[0], r[1], r[2], r[3]), w.name)
		if not made.objects.is_empty():
			out.append(made)
	return out

## Every saved template, by name.
static func load_all() -> Array:
	var out: Array = []
	for file in DirAccess.get_files_at(DIR):
		if not file.ends_with(".json"):
			continue
		var parsed: Variant = JSON.parse_string(FileAccess.get_file_as_string(DIR + file))
		if parsed is Dictionary and parsed.has("objects") and parsed.has("name"):
			out.append(parsed)
	out.sort_custom(func(a: Dictionary, b: Dictionary) -> bool: return a.name < b.name)
	return out

## Letters, digits and `_` only, lowercase; "" if nothing is left.
static func _file_name(name: String) -> String:
	var out := ""
	for character in name.to_lower().replace(" ", "_"):
		if (character >= "a" and character <= "z") or (character >= "0" and character <= "9") or character == "_":
			out += character
	return out
