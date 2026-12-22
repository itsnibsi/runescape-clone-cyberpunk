## Stamps: a `MapDocument` clip saved as JSON in `res://areas/templates/`, plus the pure mirroring of a clip. The older
## starter templates there (objects only) are clips too.

const DIR := "res://areas/templates/"

var dir := DIR

## Every stamp, by name. Each has `name`, `size`, `objects`, `npcs`, `items` and `ground`.
func all() -> Array:
	var out: Array = []
	for file in DirAccess.get_files_at(dir):
		if not file.ends_with(".json"):
			continue
		var parsed: Variant = JSON.parse_string(FileAccess.get_file_as_string(dir.path_join(file)))
		if parsed is Dictionary and parsed.has("name") and parsed.has("objects"):
			out.append(_read(parsed))
	out.sort_custom(func(a: Dictionary, b: Dictionary) -> bool: return a.name.to_lower() < b.name.to_lower())
	return out

func has(name: String) -> bool:
	return not file_name(name).is_empty() and FileAccess.file_exists(path_of(name))

func path_of(name: String) -> String:
	return dir.path_join(file_name(name) + ".json")

static func is_empty(clip: Dictionary) -> bool:
	for part: String in ["objects", "npcs", "items", "ground"]:
		if not clip.get(part, []).is_empty():
			return false
	return true

## False if it holds nothing, its name has no letter or digit, or the file cannot be written.
func save(clip: Dictionary) -> bool:
	var name: String = str(clip.get("name", "")).strip_edges()
	if file_name(name).is_empty() or is_empty(clip):
		return false
	var made := {}
	for field: String in clip:
		if field != "name" and clip[field] is Array and clip[field].is_empty():
			continue
		made[field] = _plain(clip[field])
	made.name = name
	if not made.has("objects"):
		made.objects = []
	DirAccess.make_dir_recursive_absolute(dir)
	var file := FileAccess.open(path_of(name), FileAccess.WRITE)
	if file == null:
		return false
	file.store_string(JSON.stringify(made, "\t", true) + "\n")
	return true

## False if there is none, `to` is unusable, or another stamp has it.
func rename(from: String, to: String) -> bool:
	if not has(from) or file_name(to).is_empty() or (file_name(to) != file_name(from) and has(to)):
		return false
	var parsed: Variant = JSON.parse_string(FileAccess.get_file_as_string(path_of(from)))
	if not parsed is Dictionary:
		return false
	var clip := _read(parsed)
	clip.name = to.strip_edges()
	if not save(clip):
		return false
	if file_name(to) != file_name(from):
		DirAccess.remove_absolute(path_of(from))
	return true

func remove(name: String) -> bool:
	return has(name) and DirAccess.remove_absolute(path_of(name)) == OK

## Letters, digits and `_`, lowercase; "" if nothing is left.
static func file_name(name: String) -> String:
	var out := ""
	for character in name.strip_edges().to_lower().replace(" ", "_"):
		if (character >= "a" and character <= "z") or (character >= "0" and character <= "9") or character == "_":
			out += character
	return out

## `clip` reflected left to right (`east_west`) or top to bottom. `size_of` gives the `Vector2i(width, length)` of a
## key at turn 0. The rules are the spec's mirror: turns 1 and 3 (or 0 and 2) swap, `yaw` and that side's `nudge`
## negate, and each anchor is put where its footprint is the exact reflection.
static func mirrored(clip: Dictionary, east_west: bool, size_of: Callable) -> Dictionary:
	var out := clip.duplicate(true)
	var width := int(clip.size[0])
	var height := int(clip.size[1])
	var span := width if east_west else height
	var along := "dx" if east_west else "dy"
	for o: Dictionary in out.get("objects", []):
		var size: Vector2i = size_of.call(o.key)
		var rot := posmod(int(o.get("rot", 0)), 4)
		var turned: int = [0, 3, 2, 1][rot] if east_west else [2, 1, 0, 3][rot]
		var old := _reach(size, rot, east_west)
		var made := _reach(size, turned, east_west)
		o[along] = span - 1 - int(o[along]) - old.y - made.x
		# The new turn reaches the other way on the other axis too: keep that side of the footprint where it was.
		var across := "dy" if east_west else "dx"
		o[across] = int(o[across]) + _reach(size, rot, not east_west).x - _reach(size, turned, not east_west).x
		o.rot = turned
		_flip_looks(o, east_west)
	for n: Dictionary in out.get("npcs", []):
		var size: Vector2i = size_of.call(n.key)
		n[along] = span - int(n[along]) - size.x
		if n.has("route"):
			n.route = n.route.map(func(stop: Vector2i) -> Vector2i:
				return Vector2i(span - size.x - stop.x, stop.y) if east_west else Vector2i(stop.x, span - size.x - stop.y))
	for item: Dictionary in out.get("items", []):
		item[along] = span - 1 - int(item[along])
	var rows: Array = out.get("ground", [])
	if east_west:
		out.ground = rows.map(func(row: String) -> String: return row.reverse())
	elif not rows.is_empty():
		rows.reverse()
	return out

## The first and last tile (as `x` and `y` of the result) a footprint reaches from its anchor, on one axis.
static func _reach(size: Vector2i, rot: int, east_west: bool) -> Vector2i:
	var w := size.x - 1
	var l := size.y - 1
	var xs: Array = [Vector2i(0, w), Vector2i(-l, 0), Vector2i(-w, 0), Vector2i(0, l)]
	var ys: Array = [Vector2i(0, l), Vector2i(0, w), Vector2i(-l, 0), Vector2i(-w, 0)]
	return xs[rot] if east_west else ys[rot]

static func _flip_looks(o: Dictionary, east_west: bool) -> void:
	if o.has("yaw"):
		o.yaw = -int(o.yaw)
	if o.has("nudge"):
		var nudge: Vector2i = o.nudge
		o.nudge = Vector2i(-nudge.x, nudge.y) if east_west else Vector2i(nudge.x, -nudge.y)

## JSON has no vectors: `[x, y]` on disk.
static func _plain(value: Variant) -> Variant:
	if value is Vector2i:
		return [value.x, value.y]
	if value is Array or value is PackedStringArray:
		return Array(value).map(_plain)
	if value is Dictionary:
		var out := {}
		for key: Variant in value:
			out[key] = _plain(value[key])
		return out
	return value

## JSON has only floats, and the vectors are pairs.
static func _read(parsed: Dictionary) -> Dictionary:
	var clip := {"name": str(parsed.name), "size": [1, 1], "objects": [], "npcs": [], "items": [], "ground": []}
	for field: String in parsed:
		clip[field] = parsed[field]
	clip.ground = Array(clip.ground)
	var reach := Vector2i.ONE
	for part: String in ["objects", "npcs", "items"]:
		for entry: Dictionary in clip[part]:
			for field: String in ["dx", "dy", "rot", "yaw", "scale", "wander", "from", "until"]:
				if entry.has(field):
					entry[field] = int(entry[field])
			if entry.has("nudge"):
				entry.nudge = Vector2i(int(entry.nudge[0]), int(entry.nudge[1]))
			if entry.has("route"):
				entry.route = entry.route.map(func(p: Array) -> Vector2i: return Vector2i(int(p[0]), int(p[1])))
			reach = reach.max(Vector2i(entry.dx + 1, entry.dy + 1))
	var size: Array = clip.size if parsed.has("size") else [reach.x, reach.y]
	clip.size = [int(size[0]), int(size[1])]
	return clip
