extends RefCounted
## A stand-in for the Rust `MapDocument` with the API of `docs/design/map-editor.md`, over what `ContentLibrary` reads.
## It never writes: `save` succeeds without touching the disk and says so (`written` is empty, `preview` is true).
## Differences from the real one: existing item spawns, stage conditions and zones are not read, checks are only the
## obvious ones, there is no recovery. Delete it once the real class passes the editor smoke.

const Grid := preload("res://scripts/editor/grid_math.gd")
const CONDITION := ["var", "from", "until"]

var preview := true
var _library: RefCounted
var _catalogue := {}  # key -> catalogue entry
var _vars := PackedStringArray()
var _entries := {}  # uid -> Entry
var _squares := {}  # Vector3i -> {rows: PackedStringArray, uids: Array, heights: PackedInt32Array (south first, or empty)}
var _saved := {}  # Vector3i -> hash of the square as opened or saved
var _zones: Array = []
var _saved_zones := 0
var _next_uid := 1
var _undo: Array = []  # steps: {label, changes}
var _redo: Array = []
var _open_step: Variant = null
var _depth := 0
var _spawn := Vector2i.ZERO
var _at := {}  # Vector3i(x, y, level) -> the uids covering that tile
var _edited := {}  # uid -> true, everything put in or changed since it was opened
var _differs := {}  # Vector3i -> whether the square differs from `_saved`, until it is touched again
var _mirror := 0
var _axis2 := Vector2i.ZERO
var _error := ""

# ---- opening ----

func open(content_dir: String) -> bool:
	_library = ClassDB.instantiate("ContentLibrary")
	if not _library.load(content_dir) or not _library.load_squares(content_dir):
		_error = _library.last_error()
		return false
	for key: String in _library.object_keys():
		var def: Dictionary = _library.object(key)
		var name := String(def.name)
		_catalogue[key] = {"kind": "object", "key": key, "name": name if not name.is_empty() else key.get_slice(".", 1).capitalize(),
			"category": def.category, "model": def.model, "width": def.width, "length": def.length, "wall": def.wall,
			"blocks_walk": def.blocks_walk, "size": 1}
	_read_ids(content_dir)
	_read_squares(content_dir)
	_saved.clear()
	_differs.clear()
	_saved_zones = hash(_zones)
	return true

## NPC and item keys come from the id lock: `ContentLibrary` only looks them up by id.
func _read_ids(content_dir: String) -> void:
	var table := ""
	for line: String in FileAccess.get_file_as_string(content_dir.path_join("ids.lock")).split("\n"):
		line = line.strip_edges()
		if line.begins_with("["):
			table = line.trim_prefix("[").trim_suffix("]")
			continue
		if not line.contains("="):
			continue
		var key := table + "." + line.get_slice("=", 0).strip_edges().trim_prefix("\"").trim_suffix("\"")
		var id := line.get_slice("=", 1).strip_edges().to_int()
		if table == "var":
			_vars.append(key)
		elif table == "npc" or table == "item":
			var def: Dictionary = _library.npc(id) if table == "npc" else _library.item(id)
			if def.is_empty():
				continue
			_catalogue[key] = {"kind": table, "key": key, "name": def.name, "category": "people" if table == "npc" else "items",
				"model": def.model, "width": 1, "length": 1, "wall": false, "blocks_walk": false, "size": def.get("size", 1)}

func _read_squares(content_dir: String) -> void:
	var hills := {}
	for hill: Dictionary in _library.hills():
		hills[hill.square] = hill.heights
	for file: String in DirAccess.get_files_at(content_dir.path_join("maps")):
		if not file.ends_with(".toml"):
			continue
		var parts := file.trim_suffix(".toml").split("_")
		var at := Vector2i(parts[0].to_int(), parts[1].to_int())
		for level: int in _library.levels():
			var key := Vector3i(at.x, at.y, level)
			if _squares.has(key):
				continue
			var data: Dictionary = _library.square(at, level)
			if data.is_empty():
				continue
			var made := {"rows": data.rows.duplicate(), "uids": [], "heights": PackedInt32Array()}
			if level == 0 and hills.has(at):
				var steps := PackedInt32Array()
				for metres: float in hills[at]:
					steps.append(roundi(metres / 0.25))
				made.heights = steps
			_squares[key] = made
			for placed: Dictionary in data.objects:
				_adopt(key, {"kind": "object", "key": placed.key, "tile": Vector2i(placed.x, placed.y), "rot": placed.rot,
					"nudge": placed.nudge, "yaw": placed.yaw, "scale": placed.scale})
			for npc: Dictionary in data.npcs:
				_adopt(key, {"kind": "npc", "key": npc.key, "tile": Vector2i(npc.x, npc.y), "wander": npc.wander, "route": [] as Array[Vector2i]})
	var text := FileAccess.get_file_as_string(content_dir.path_join("maps/0_0.toml"))
	var found := RegEx.create_from_string("spawn = \\{ x = (-?\\d+), y = (-?\\d+) \\}").search(text)
	if found != null:
		_spawn = Vector2i(found.get_string(1).to_int(), found.get_string(2).to_int())

## Keep what square `key` was like before its first change, to tell whether it differs since.
func _touch(key: Vector3i) -> void:
	_differs.erase(key)
	if not _saved.has(key):
		_saved[key] = _hash(key)

func _adopt(square_key: Vector3i, entry_made: Dictionary) -> void:
	entry_made.uid = _next_uid
	entry_made.level = square_key.z
	_next_uid += 1
	_entries[entry_made.uid] = entry_made
	_squares[square_key].uids.append(entry_made.uid)
	_index(entry_made, true)

## Note which tiles `e` covers, so that looking under a tile does not walk the whole map.
func _index(e: Dictionary, add: bool) -> void:
	for tile: Vector2i in _covers(e):
		var at := Vector3i(tile.x, tile.y, e.level)
		if add:
			if not _at.has(at):
				_at[at] = []
			_at[at].append(e.uid)
		elif _at.has(at):
			_at[at].erase(e.uid)

func last_error() -> String:
	return _error

# ---- queries ----

func catalogue() -> Array:
	return _catalogue.values()

func vars() -> PackedStringArray:
	return _vars

func squares() -> Array[Vector3i]:
	var keys: Array[Vector3i] = []
	keys.assign(_squares.keys())
	return keys

func square(at: Vector2i, level: int) -> Dictionary:
	var key := Vector3i(at.x, at.y, level)
	if not _squares.has(key):
		return {}
	var objects := []
	var npcs := []
	var items := []
	for uid: int in _squares[key].uids:
		var e: Dictionary = _entries[uid]
		var made := e.duplicate(true)
		made.x = e.tile.x
		made.y = e.tile.y
		match e.kind:
			"object":
				objects.append(made)
			"npc":
				made.leash = 0
				npcs.append(made)
			"item":
				items.append(made)
	return {"rows": _squares[key].rows, "objects": objects, "npcs": npcs, "items": items}

func heights(at: Vector2i) -> PackedFloat32Array:
	var key := Vector3i(at.x, at.y, 0)
	var metres := PackedFloat32Array()
	if _squares.has(key):
		for step: int in _squares[key].heights:
			metres.append(step * 0.25)
	return metres

func entry(uid: int) -> Dictionary:
	return _entries.get(uid, {}).duplicate(true)

func footprint(key: String, tile: Vector2i, rot: int) -> Array[Vector2i]:
	var def: Dictionary = _catalogue.get(key, {})
	if def.is_empty() or def.wall:
		return [tile]
	if def.kind == "npc":
		return Grid.footprint(def.size, def.size, tile, 0)
	return Grid.footprint(def.width, def.length, tile, rot)

func _covers(e: Dictionary) -> Array[Vector2i]:
	return footprint(e.key, e.tile, e.get("rot", 0))

func pick(tile: Vector2i, level: int) -> PackedInt64Array:
	var found := PackedInt64Array()
	for uid: int in _at.get(Vector3i(tile.x, tile.y, level), []):
		found.append(uid)
	found.reverse()
	return found

func in_rect(rect: Rect2i, level: int, kinds: PackedStringArray) -> PackedInt64Array:
	var found := PackedInt64Array()
	var seen := {}
	for y in range(rect.position.y, rect.end.y):
		for x in range(rect.position.x, rect.end.x):
			for uid: int in _at.get(Vector3i(x, y, level), []):
				if not seen.has(uid) and (kinds.is_empty() or kinds.has(_entries[uid].kind)):
					seen[uid] = true
					found.append(uid)
	return found

func ground_at(tile: Vector2i, level: int) -> String:
	var key := Grid.square_of(tile, level)
	if not _squares.has(key):
		return "."
	return _squares[key].rows[63 - posmod(tile.y, 64)][posmod(tile.x, 64)]

func corner_height(corner: Vector2i) -> int:
	var key := Grid.square_of(corner, 0)
	if not _squares.has(key) or _squares[key].heights.is_empty():
		return 0
	return _squares[key].heights[posmod(corner.y, 64) * 64 + posmod(corner.x, 64)]

func loose_limits(key: String) -> Dictionary:
	var def: Dictionary = _catalogue.get(key, {})
	if def.is_empty() or def.wall:
		return {"nudge": 0, "yaw": 0, "scale_min": 100, "scale_max": 100}
	var limits: Array = [50, 45, 50, 200]
	if def.blocks_walk:
		var area: int = def.width * def.length
		limits = [25, 45, 80, 125] if area == 1 else ([20, 15, 90, 115] if area <= 12 else [15, 6, 95, 105])
	return {"nudge": limits[0], "yaw": limits[1], "scale_min": limits[2], "scale_max": limits[3]}

## Whether two entries can ever be there at the same time.
func _together(a: Dictionary, b: Dictionary) -> bool:
	if String(a.get("var", "")).is_empty() or a.get("var") != b.get("var"):
		return true
	return maxi(a.get("from", -0x7fffffff), b.get("from", -0x7fffffff)) < mini(a.get("until", 0x7fffffff), b.get("until", 0x7fffffff))

func _refusal(e: Dictionary) -> String:
	var def: Dictionary = _catalogue.get(e.get("key", ""), {})
	if def.is_empty():
		return "unknown key"
	var tiles := footprint(e.key, e.tile, e.get("rot", 0))
	for tile: Vector2i in tiles:
		if ground_at(tile, e.level) == ".":
			return "off the ground"
	var near := {}
	for tile: Vector2i in tiles:
		for uid: int in _at.get(Vector3i(tile.x, tile.y, e.level), []):
			near[uid] = true
	for uid: int in near:
		var other: Dictionary = _entries[uid]
		if uid == e.get("uid", 0) or not _together(e, other):
			continue
		if other.key == e.key and other.tile == e.tile and other.get("rot", 0) == e.get("rot", 0):
			return "already here"
		var theirs: Dictionary = _catalogue.get(other.key, {})
		if def.kind == "object" and other.kind == "object" and def.blocks_walk and theirs.blocks_walk and not def.wall and not theirs.wall \
				and _covers(other).any(func(t: Vector2i) -> bool: return tiles.has(t)):
			return "overlaps %s" % theirs.name
	return ""

func check_place(entries: Array) -> Array:
	return entries.map(func(e: Dictionary) -> String: return _refusal(_filled(e)))

# ---- mirror ----

func set_mirror(axes: int, axis2: Vector2i) -> void:
	_mirror = axes
	_axis2 = axis2

func mirrored(entries: Array) -> Array:
	var twin_list := []
	var seen := {}
	for e: Dictionary in entries:
		seen[_same(_filled(e))] = true
	for axis: int in [1, 2]:
		if _mirror & axis == 0:
			continue
		var add := []
		for e: Dictionary in entries + twin_list:
			var twin := _twin(_filled(e), axis)
			if not seen.has(_same(twin)):
				seen[_same(twin)] = true
				add.append(twin)
		twin_list.append_array(add)
	return twin_list

func _same(e: Dictionary) -> Array:
	return [e.key, e.level, e.tile, e.get("rot", 0)]

func _twin(e: Dictionary, axis: int) -> Dictionary:
	var twin := e.duplicate(true)
	twin.erase("uid")
	var def: Dictionary = _catalogue.get(e.key, {})
	var npc: bool = e.kind == "npc"
	var placed := Grid.mirror_placement(e.tile, e.get("rot", 0), def.get("size", 1) if npc else def.get("width", 1),
		def.get("size", 1) if npc else def.get("length", 1), def.get("wall", false), axis, _axis2)
	twin.tile = placed[0]
	if e.kind == "object":
		twin.rot = placed[1]
		twin.yaw = -twin.yaw
		twin.nudge = Vector2i(-twin.nudge.x, twin.nudge.y) if axis == 1 else Vector2i(twin.nudge.x, -twin.nudge.y)
	elif npc:
		var route: Array[Vector2i] = []
		for stop: Vector2i in twin.route:
			route.append(Grid.mirror_tile(stop, axis, _axis2))
		twin.route = route
	return twin

## The entries that are twins of `uids` under the mirror, not counting `uids` themselves.
func twins(uids: PackedInt64Array) -> PackedInt64Array:
	var found := PackedInt64Array()
	if _mirror == 0:
		return found
	var chosen := []
	for uid: int in uids:
		if _entries.has(uid):
			chosen.append(_entries[uid])
	for twin: Dictionary in mirrored(chosen):
		for uid: int in pick(twin.tile, twin.level):
			if _same(_entries[uid]) == _same(twin) and not uids.has(uid) and not found.has(uid):
				found.append(uid)
	return found

func _with_twins(uids: PackedInt64Array) -> Array:
	var all := []
	for uid: int in uids:
		if _entries.has(uid) and not all.has(uid):
			all.append(uid)
	all.append_array(Array(twins(uids)))
	return all

# ---- editing ----

func begin(label: String) -> void:
	if _depth == 0:
		_open_step = {"label": label, "changes": []}
	_depth += 1

func commit() -> void:
	if _depth == 0:
		return
	_depth -= 1
	if _depth == 0:
		if not _open_step.changes.is_empty():
			_undo.append(_open_step)
			_redo.clear()
		_open_step = null

func cancel() -> Dictionary:
	var delta := _delta()
	if _open_step != null:
		_revert(_open_step.changes, delta)
	_open_step = null
	_depth = 0
	return _finish(delta)

func _delta() -> Dictionary:
	return {"by_square": {}, "zones": false}

func _square_delta(delta: Dictionary, key: Vector3i) -> Dictionary:
	if not delta.by_square.has(key):
		delta.by_square[key] = {"added": {}, "removed": {}, "ground": false, "heights": false}
	return delta.by_square[key]

func _finish(delta: Dictionary) -> Dictionary:
	var out := []
	for key: Vector3i in delta.by_square:
		var d: Dictionary = delta.by_square[key]
		var added := []
		for uid: int in d.added:
			if _entries.has(uid):
				added.append(_entries[uid].duplicate(true))
		out.append({"square": key, "added": added, "removed": PackedInt64Array(d.removed.keys()), "ground": d.ground, "heights": d.heights})
	return {"ok": true, "error": "", "squares": out, "zones": delta.zones, "backup": ""}

func _fail(error: String) -> Dictionary:
	return {"ok": false, "error": error, "squares": [], "zones": false, "backup": ""}

func _note_removed(delta: Dictionary, key: Vector3i, uid: int) -> void:
	var d := _square_delta(delta, key)
	d.added.erase(uid)
	d.removed[uid] = true

func _note_added(delta: Dictionary, key: Vector3i, uid: int) -> void:
	_square_delta(delta, key).added[uid] = true

## Do one change (`forward`) or take it back.
func _change(change: Dictionary, forward: bool, delta: Dictionary) -> void:
	match change.type:
		"replace":
			_touch(Grid.square_of(change.old.tile, change.old.level))
			_touch(Grid.square_of(change.new.tile, change.new.level))
		"insert", "remove":
			_touch(Grid.square_of(change.entry.tile, change.entry.level))
		"tiles", "corners", "square":
			_touch(change.square)
		"spawn":
			_touch(Vector3i.ZERO)
	match change.type:
		"insert", "remove":
			var key := Grid.square_of(change.entry.tile, change.entry.level)
			var uid: int = change.entry.uid
			if (change.type == "insert") == forward:
				_entries[uid] = change.entry.duplicate(true)
				_squares[key].uids.insert(mini(change.index, _squares[key].uids.size()), uid)
				_index(_entries[uid], true)
				_edited[uid] = true
				_note_added(delta, key, uid)
			else:
				_index(_entries[uid], false)
				_entries.erase(uid)
				_squares[key].uids.erase(uid)
				_note_removed(delta, key, uid)
		"replace":
			var uid: int = change.new.uid
			var from: Dictionary = change.old if forward else change.new
			var to: Dictionary = change.new if forward else change.old
			var a := Grid.square_of(from.tile, from.level)
			var b := Grid.square_of(to.tile, to.level)
			_index(_entries[uid], false)
			_entries[uid] = to.duplicate(true)
			_index(_entries[uid], true)
			_edited[uid] = true
			if a != b:
				_squares[a].uids.erase(uid)
				_squares[b].uids.append(uid)
			_note_removed(delta, a, uid)
			_note_added(delta, b, uid)
		"tiles":
			var rows: PackedStringArray = _squares[change.square].rows
			for at: Vector2i in change.tiles:
				var row := 63 - at.y
				var line := rows[row]
				rows[row] = line.substr(0, at.x) + change.tiles[at][1 if forward else 0] + line.substr(at.x + 1)
			_squares[change.square].rows = rows
			_square_delta(delta, change.square).ground = true
		"corners":
			var now: PackedInt32Array = _squares[change.square].heights
			if now.is_empty():
				now.resize(4096)
			for index: int in change.corners:
				now[index] = change.corners[index][1 if forward else 0]
			_squares[change.square].heights = now
			_square_delta(delta, change.square).heights = true
		"square":
			if forward:
				_squares[change.square] = change.data.duplicate(true)
			else:
				_squares.erase(change.square)
			_square_delta(delta, change.square).ground = true
		"spawn":
			_spawn = change.new if forward else change.old
		"zones":
			_zones = (change.new if forward else change.old).duplicate(true)
			delta.zones = true

func _do(change: Dictionary, delta: Dictionary) -> void:
	_change(change, true, delta)
	_open_step.changes.append(change)

func _revert(changes: Array, delta: Dictionary) -> void:
	for i in range(changes.size() - 1, -1, -1):
		_change(changes[i], false, delta)

func _filled(made: Dictionary) -> Dictionary:
	var e := made.duplicate(true)
	if not e.has("kind"):
		e.kind = _catalogue.get(e.key, {}).get("kind", "object")
	e.level = int(e.get("level", 0))
	e.tile = Vector2i(e.get("tile", Vector2i.ZERO))
	for field: String in CONDITION:
		if e.has(field) and (e[field] == null or str(e[field]).is_empty()):
			e.erase(field)
	if e.kind == "object":
		e.rot = posmod(int(e.get("rot", 0)), 4)
		e.nudge = Vector2i(e.get("nudge", Vector2i.ZERO))
		e.yaw = int(e.get("yaw", 0))
		e.scale = int(e.get("scale", 100))
	elif e.kind == "npc":
		e.wander = int(e.get("wander", 0))
		var route: Array[Vector2i] = []
		route.assign(e.get("route", []))
		e.route = route
	return e

func _remove(uid: int, delta: Dictionary) -> void:
	var e: Dictionary = _entries[uid]
	var key := Grid.square_of(e.tile, e.level)
	_do({"type": "remove", "entry": e.duplicate(true), "index": _squares[key].uids.find(uid)}, delta)

func _clear_edge(tile: Vector2i, level: int, rot: int, incoming: Dictionary, delta: Dictionary) -> void:
	for edge: Array in [[tile, rot], [tile + Grid.EDGE_STEP[rot], (rot + 2) % 4]]:
		for uid: int in pick(edge[0], level):
			var e: Dictionary = _entries[uid]
			if e.kind == "object" and _catalogue[e.key].wall and e.rot == edge[1] and e.tile == edge[0] and _together(e, incoming):
				_remove(uid, delta)

## Put `filled` entries in as one step, or none of them.
func _insert(label: String, filled: Array) -> Dictionary:
	begin(label)
	var mine: int = _open_step.changes.size()
	var delta := _delta()
	for e: Dictionary in filled:
		var def: Dictionary = _catalogue.get(e.key, {})
		var target := Grid.square_of(e.tile, e.level)
		var why := _refusal(e) if not def.get("wall", false) else ("" if ground_at(e.tile, e.level) != "." else "off the ground")
		if why.is_empty() and not _squares.has(target):
			why = "no map square here"
		if not why.is_empty():
			_revert(_open_step.changes.slice(mine), _delta())
			_open_step.changes.resize(mine)
			commit()
			return _fail("%s: %s" % [def.get("name", e.key), why])
		if def.wall:
			_clear_edge(e.tile, e.level, e.rot, e, delta)
		e.uid = _next_uid
		_next_uid += 1
		_do({"type": "insert", "entry": e, "index": _squares[target].uids.size()}, delta)
	commit()
	return _finish(delta)

func place(entries: Array) -> Dictionary:
	var filled: Array = entries.map(_filled)
	filled.append_array(mirrored(filled))
	return _insert("Place %s" % _name_of(filled), filled)

func _name_of(entries: Array) -> String:
	if entries.is_empty():
		return "nothing"
	var name: String = _catalogue.get(entries[0].key, {}).get("name", entries[0].key)
	return name if entries.size() == 1 else "%d x %s" % [entries.size(), name]

func erase(uids: PackedInt64Array) -> Dictionary:
	var all := _with_twins(uids)
	begin("Delete %s" % _name_of(all.map(func(u: int) -> Dictionary: return _entries[u])))
	var delta := _delta()
	for uid: int in all:
		_remove(uid, delta)
	commit()
	return _finish(delta)

## Replace each of `changes` (uid -> new entry) as one step, or none.
func _replace_all(label: String, changes: Dictionary) -> Dictionary:
	begin(label)
	var mine: int = _open_step.changes.size()
	var delta := _delta()
	for uid: int in changes:
		var to: Dictionary = changes[uid]
		var why := ""
		if to.kind != "item" and ground_at(to.tile, to.level) == ".":
			why = "off the ground"
		elif not _squares.has(Grid.square_of(to.tile, to.level)):
			why = "no map square there"
		if not why.is_empty():
			_revert(_open_step.changes.slice(mine), _delta())
			_open_step.changes.resize(mine)
			commit()
			return _fail(why)
		_do({"type": "replace", "old": _entries[uid].duplicate(true), "new": to}, delta)
	commit()
	return _finish(delta)

func move_by(uids: PackedInt64Array, by: Vector2i, level_by: int) -> Dictionary:
	var changes := {}
	for uid: int in uids:
		if not _entries.has(uid):
			continue
		var moving := {uid: by}
		for other: int in twins(PackedInt64Array([uid])):
			if uids.has(other):
				continue
			var theirs := by
			if (_mirror & 1) != 0 and _entries[other].tile.x != _entries[uid].tile.x:
				theirs.x = -by.x
			if (_mirror & 2) != 0 and _entries[other].tile.y != _entries[uid].tile.y:
				theirs.y = -by.y
			moving[other] = theirs
		for who: int in moving:
			var to := entry(who)
			to.tile += moving[who]
			to.level += level_by
			if to.kind == "npc":
				for i in to.route.size():
					to.route[i] += moving[who]
			changes[who] = to
	return _replace_all("Move %s" % _name_of(changes.values()), changes)

func rotate(uids: PackedInt64Array, turns: int, pivot2: Vector2i) -> Dictionary:
	var changes := {}
	for uid: int in uids:
		if not _entries.has(uid):
			continue
		var to := entry(uid)
		to.tile = _turn_tile(to.tile, turns, pivot2)
		if to.kind == "object":
			to.rot = posmod(to.rot + turns, 4)
			to.nudge = Grid.turned(to.nudge, turns)
		elif to.kind == "npc":
			for i in to.route.size():
				to.route[i] = _turn_tile(to.route[i], turns, pivot2)
		changes[uid] = to
	return _replace_all("Turn %s" % _name_of(changes.values()), changes)

func _turn_tile(tile: Vector2i, turns: int, pivot2: Vector2i) -> Vector2i:
	var at := pivot2 + Grid.turned(tile * 2 + Vector2i.ONE - pivot2, turns) - Vector2i.ONE
	return Vector2i(floori(at.x / 2.0), floori(at.y / 2.0))

func set_fields(uid: int, fields: Dictionary) -> Dictionary:
	if not _entries.has(uid):
		return _fail("nothing to change")
	var changes := {}
	var mine := entry(uid)
	mine.merge(fields, true)
	changes[uid] = _filled(mine)
	for target: int in twins(PackedInt64Array([uid])):
		var theirs := entry(target)
		# Only what reads the same from both sides is carried over.
		for field: String in ["key", "scale", "wander"] + CONDITION:
			if fields.has(field):
				theirs[field] = fields[field]
		changes[target] = _filled(theirs)
	return _replace_all("Change %s" % _name_of([_entries[uid]]), changes)

func reflect(uids: PackedInt64Array) -> Dictionary:
	var chosen := []
	for uid: int in uids:
		if _entries.has(uid):
			chosen.append(_entries[uid])
	var made := mirrored(chosen).filter(func(twin: Dictionary) -> bool:
		return not Array(pick(twin.tile, twin.level)).any(func(u: int) -> bool: return _same(_entries[u]) == _same(twin)))
	if made.is_empty():
		return _finish(_delta())
	return _insert("Reflect %s" % _name_of(made), made)

func replace_key(from: String, to: String, uids: PackedInt64Array) -> Dictionary:
	var changes := {}
	for uid: int in (Array(uids) if not uids.is_empty() else _entries.keys()):
		if _entries.has(uid) and _entries[uid].key == from and _catalogue.has(to):
			var made := entry(uid)
			made.key = to
			changes[uid] = made
	return _replace_all("Replace %d x %s" % [changes.size(), _catalogue.get(from, {}).get("name", from)], changes)

func _spread_tiles(tiles: Array) -> Array:
	var all := {}
	for tile: Vector2i in tiles:
		all[tile] = true
	for axis: int in [1, 2]:
		if _mirror & axis != 0:
			for tile: Vector2i in all.keys():
				all[Grid.mirror_tile(tile, axis, _axis2)] = true
	return all.keys()

func paint_ground(tiles: Array[Vector2i], level: int, surface: String) -> Dictionary:
	begin("Paint ground")
	var delta := _delta()
	var by_square := {}
	for tile: Vector2i in _spread_tiles(tiles):
		var key := Grid.square_of(tile, level)
		var old := ground_at(tile, level)
		if _squares.has(key) and old != surface:
			if not by_square.has(key):
				by_square[key] = {}
			by_square[key][Vector2i(posmod(tile.x, 64), posmod(tile.y, 64))] = [old, surface]
	for key: Vector3i in by_square:
		_do({"type": "tiles", "square": key, "tiles": by_square[key]}, delta)
	commit()
	return _finish(delta)

func fill_ground(tile: Vector2i, level: int, surface: String) -> Dictionary:
	var from := ground_at(tile, level)
	if from == surface:
		return _finish(_delta())
	var centre := Grid.square_of(tile, level)
	var area := Rect2i(Vector2i(centre.x - 1, centre.y - 1) * 64, Vector2i(192, 192))
	var seen := {tile: true}
	var stack: Array[Vector2i] = [tile]
	var found: Array[Vector2i] = []
	while not stack.is_empty():
		var at: Vector2i = stack.pop_back()
		found.append(at)
		for step: Vector2i in Grid.EDGE_STEP:
			var next := at + step
			if not seen.has(next) and area.has_point(next) and _squares.has(Grid.square_of(next, level)) and ground_at(next, level) == from:
				seen[next] = true
				stack.append(next)
	return paint_ground(found, level, surface)

func paint_height(corners: Array[Vector2i], mode: String, amount: int) -> Dictionary:
	var all := {}
	for corner: Vector2i in corners:
		all[corner] = true
	for axis: int in [1, 2]:
		if _mirror & axis != 0:
			for corner: Vector2i in all.keys():
				all[Grid.mirror_corner(corner, axis, _axis2)] = true
	var by_square := {}
	for corner: Vector2i in all:
		var key := Grid.square_of(corner, 0)
		if not _squares.has(key):
			continue
		var old := corner_height(corner)
		var new := old + amount if mode == "add" else amount
		if mode == "smooth":
			var sum := 0
			for dx in range(-1, 2):
				for dy in range(-1, 2):
					sum += corner_height(corner + Vector2i(dx, dy))
			new = roundi(sum / 9.0)
		if new != old:
			if not by_square.has(key):
				by_square[key] = {}
			by_square[key][posmod(corner.y, 64) * 64 + posmod(corner.x, 64)] = [old, new]
	begin("Shape ground")
	var delta := _delta()
	for key: Vector3i in by_square:
		_do({"type": "corners", "square": key, "corners": by_square[key]}, delta)
	commit()
	return _finish(delta)

func _walls(key: String, edges: Array, level: int, label: String) -> Dictionary:
	var entries := []
	for edge: Array in edges:
		if ground_at(edge[0], level) != ".":
			entries.append({"kind": "object", "key": key, "tile": edge[0], "rot": edge[1], "level": level})
	if entries.is_empty():
		return _fail("no ground for a wall here")
	begin(label)
	var delta := place(entries)
	commit()
	return delta

func wall_line(key: String, from: Vector2i, to: Vector2i, level: int) -> Dictionary:
	var edges := []
	if from.y == to.y:
		for x in range(mini(from.x, to.x), maxi(from.x, to.x)):
			edges.append([Vector2i(x, from.y), 2])
	elif from.x == to.x:
		for y in range(mini(from.y, to.y), maxi(from.y, to.y)):
			edges.append([Vector2i(from.x, y), 1])
	return _walls(key, edges, level, "Draw %d walls" % edges.size())

func wall_room(key: String, rect: Rect2i, level: int) -> Dictionary:
	var edges := []
	for x in range(rect.position.x, rect.end.x):
		edges.append([Vector2i(x, rect.end.y - 1), 0])
		edges.append([Vector2i(x, rect.position.y), 2])
	for y in range(rect.position.y, rect.end.y):
		edges.append([Vector2i(rect.position.x, y), 1])
		edges.append([Vector2i(rect.end.x - 1, y), 3])
	return _walls(key, edges, level, "Room %d x %d" % [rect.size.x, rect.size.y])

func set_spawn(tile: Vector2i) -> Dictionary:
	if ground_at(tile, 0) == ".":
		return _fail("off the ground")
	begin("Move the spawn")
	var delta := _delta()
	_do({"type": "spawn", "old": _spawn, "new": tile}, delta)
	commit()
	return _finish(delta)

func create_square(at: Vector2i, level: int) -> Dictionary:
	if _squares.has(Vector3i(at.x, at.y, level)):
		return _fail("that square exists")
	return create_region(Rect2i(at, Vector2i.ONE), level, "d" if level >= 0 else "c")

func create_region(region: Rect2i, level: int, surface: String) -> Dictionary:
	begin("New region %d x %d" % [region.size.x, region.size.y])
	var delta := _delta()
	for at: Vector2i in Grid.rect_tiles(region):
		var key := Vector3i(at.x, at.y, level)
		if _squares.has(key):
			continue
		var rows := PackedStringArray()
		for i in 64:
			# A new upper floor starts as air, to be floored where the building is.
			rows.append((surface if level <= 0 else ".").repeat(64))
		_do({"type": "square", "square": key, "data": {"rows": rows, "uids": [], "heights": PackedInt32Array()}}, delta)
	commit()
	return _finish(delta)

# ---- zones ----

func zones() -> Array:
	return _zones.duplicate(true)

func set_zone(index: int, zone: Dictionary) -> Dictionary:
	var next := _zones.duplicate(true)
	var label := "Draw a zone"
	if index < 0:
		if zone.is_empty():
			return _fail("no zone to add")
		next.append(zone)
	elif index >= next.size():
		return _fail("no such zone")
	elif zone.is_empty():
		next.remove_at(index)
		label = "Delete a zone"
	else:
		next[index] = zone
		label = "Change a zone"
	begin(label)
	var delta := _delta()
	_do({"type": "zones", "old": _zones.duplicate(true), "new": next}, delta)
	commit()
	return _finish(delta)

# ---- clips ----

func copy(uids: PackedInt64Array, rect: Rect2i, level: int, with_ground: bool) -> Dictionary:
	var chosen := []
	var tiles := []
	for uid: int in uids:
		if _entries.has(uid):
			chosen.append(_entries[uid])
			tiles.append_array(_covers(_entries[uid]))
	if rect.size == Vector2i.ZERO:
		rect = Grid.bounds(tiles)
	var clip := {"name": "", "size": [rect.size.x, rect.size.y], "objects": [], "npcs": [], "items": [], "ground": []}
	for e: Dictionary in chosen:
		var made := {"key": e.key, "dx": e.tile.x - rect.position.x, "dy": e.tile.y - rect.position.y}
		for field: String in CONDITION:
			if e.has(field):
				made[field] = e[field]
		if e.kind == "object":
			made.merge({"rot": e.rot, "nudge": [e.nudge.x, e.nudge.y], "yaw": e.yaw, "scale": e.scale})
		elif e.kind == "npc":
			made.merge({"wander": e.wander, "route": e.route.map(func(t: Vector2i) -> Array: return [t.x - rect.position.x, t.y - rect.position.y])})
		clip[e.kind + "s"].append(made)
	if with_ground:
		for row in rect.size.y:
			var line := ""
			for x in rect.size.x:
				line += ground_at(Vector2i(rect.position.x + x, rect.end.y - 1 - row), level)
			clip.ground.append(line)
	return clip

func _clip_tile(offset: Vector2i, size: Vector2i, turns: int) -> Vector2i:
	match posmod(turns, 4):
		1: return Vector2i(size.y - 1 - offset.y, offset.x)
		2: return size - Vector2i.ONE - offset
		3: return Vector2i(offset.y, size.x - 1 - offset.x)
	return offset

func clip_entries(clip: Dictionary, at: Vector2i, level: int, turns: int) -> Array:
	var out := []
	var size := Vector2i(int(clip.size[0]), int(clip.size[1]))
	for kind: String in ["object", "npc", "item"]:
		for c: Dictionary in clip.get(kind + "s", []):
			var e := {"kind": kind, "key": c.key, "level": level,
				"tile": at + _clip_tile(Vector2i(int(c.get("dx", c.get("x", 0))), int(c.get("dy", c.get("y", 0)))), size, turns)}
			for field: String in CONDITION:
				if c.has(field):
					e[field] = c[field]
			if kind == "object":
				var nudge: Array = c.get("nudge", [0, 0])
				e.merge({"rot": int(c.get("rot", 0)) + turns, "nudge": Grid.turned(Vector2i(int(nudge[0]), int(nudge[1])), turns),
					"yaw": int(c.get("yaw", 0)), "scale": int(c.get("scale", 100))})
			elif kind == "npc":
				e.wander = int(c.get("wander", 0))
				e.route = (c.get("route", []) as Array).map(func(t: Array) -> Vector2i: return at + _clip_tile(Vector2i(int(t[0]), int(t[1])), size, turns))
			out.append(_filled(e))
	return out

func stamp(clip: Dictionary, at: Vector2i, level: int, turns: int) -> Dictionary:
	var name := String(clip.get("name", ""))
	begin("Stamp %s" % (name if not name.is_empty() else "selection"))
	var deltas := []
	var size := Vector2i(int(clip.size[0]), int(clip.size[1]))
	var by_surface := {}
	var ground: Array = clip.get("ground", [])
	for row in ground.size():
		var line: String = ground[row]
		for x in line.length():
			if line[x] != ".":
				if not by_surface.has(line[x]):
					by_surface[line[x]] = [] as Array[Vector2i]
				by_surface[line[x]].append(at + _clip_tile(Vector2i(x, size.y - 1 - row), size, turns))
	for surface: String in by_surface:
		deltas.append(paint_ground(by_surface[surface], level, surface))
	var entries := clip_entries(clip, at, level, turns)
	if not entries.is_empty():
		deltas.append(place(entries))
	for delta: Dictionary in deltas:
		if not delta.ok:
			cancel()
			return _fail(delta.error)
	commit()
	return _join(deltas)

## One Delta for several made one after the other.
func _join(deltas: Array) -> Dictionary:
	var joined := _delta()
	for delta: Dictionary in deltas:
		for s: Dictionary in delta.squares:
			var d := _square_delta(joined, s.square)
			d.ground = d.ground or s.ground
			d.heights = d.heights or s.heights
			for uid: int in s.removed:
				_note_removed(joined, s.square, uid)
			for e: Dictionary in s.added:
				d.added[e.uid] = true
	return _finish(joined)

# ---- history ----

func undo() -> Dictionary:
	var delta := _delta()
	if not _undo.is_empty() and _depth == 0:
		var step: Dictionary = _undo.pop_back()
		_revert(step.changes, delta)
		_redo.append(step)
	return _finish(delta)

func redo() -> Dictionary:
	var delta := _delta()
	if not _redo.is_empty() and _depth == 0:
		var step: Dictionary = _redo.pop_back()
		for change: Dictionary in step.changes:
			_change(change, true, delta)
		_undo.append(step)
	return _finish(delta)

func undo_label() -> String:
	return "" if _undo.is_empty() else _undo.back().label

func redo_label() -> String:
	return "" if _redo.is_empty() else _redo.back().label

# ---- checks and files ----

func problems() -> Array:
	var found := []
	# Only what was edited: what was read is taken to have loaded.
	for uid: int in _edited:
		if not _entries.has(uid):
			continue
		var e: Dictionary = _entries[uid]
		if _catalogue.get(e.key, {}).get("wall", false):
			continue
		var why := _refusal(e)
		if not why.is_empty():
			found.append({"severity": "error", "code": why, "message": "%s %s" % [_name_of([e]), why],
				"square": Grid.square_of(e.tile, e.level), "tile": e.tile, "uid": uid})
	return found

func _hash(key: Vector3i) -> int:
	if not _squares.has(key):
		return 0
	var s: Dictionary = _squares[key]
	var entries: Array = s.uids.map(func(u: int) -> String:
		var e: Dictionary = _entries[u].duplicate()
		e.erase("uid")
		return var_to_str(e))
	entries.sort()
	var flat: bool = s.heights.count(0) == s.heights.size()
	return hash([s.rows, entries, PackedInt32Array() if flat else s.heights, _spawn if key == Vector3i.ZERO else Vector2i.ZERO])

func dirty() -> Array[Vector3i]:
	var out: Array[Vector3i] = []
	for key: Vector3i in _saved:
		if not _differs.has(key):
			_differs[key] = _saved[key] != _hash(key)
		if _differs[key]:
			out.append(key)
	if hash(_zones) != _saved_zones:
		out.append(Vector3i(0, 0, 9999))  # the zones file
	return out

func changed_on_disk() -> Array[Vector3i]:
	return []

func reload_from_disk(_which: Array[Vector3i]) -> Dictionary:
	return _finish(_delta())

func save(_force: bool) -> Dictionary:
	for key: Vector3i in _saved:
		_saved[key] = _hash(key)
	_differs.clear()
	_saved_zones = hash(_zones)
	return {"ok": true, "written": PackedStringArray(), "error": "", "problems": problems(), "conflicts": []}

func save_over() -> Dictionary:
	return save(true)

func set_recovery_dir(_path: String) -> void:
	pass

func recovery() -> Dictionary:
	return {}

func recover() -> Dictionary:
	return _finish(_delta())

func discard_recovery() -> void:
	pass
