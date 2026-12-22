extends RefCounted
## A `MapDocument` for the panel previews and smoke only: the real squares read through `ContentLibrary`, edits kept in
## memory, nothing written. It implements what the panels call, with the shapes of `docs/design/map-editor.md`.

const Catalogue := preload("res://scripts/editor/panels/catalogue.gd")

var cat := Catalogue.new()
var entries := {}  # uid -> Entry
var _squares := {}  # Vector3i -> true
var _dirty := {}
var _next := 1
var _undo: Array = []
var _open := false
var _label := ""
## What the next `save` answers, for the dialogs: "" for a clean save, "errors" or "conflicts".
var save_result := ""
var recovery_offer := {}
var saved := 0

func open(dir: String) -> bool:
	cat.load_content(dir)
	var library: RefCounted = ClassDB.instantiate("ContentLibrary")
	library.load(dir)
	library.load_squares(dir)
	for file in DirAccess.get_files_at(dir.path_join("maps")):
		if not file.ends_with(".toml"):
			continue
		var parts := file.get_basename().split("_")
		var square := Vector3i(int(parts[0]), int(parts[1]), int(parts[2]) if parts.size() > 2 else 0)
		_squares[square] = true
		var read: Dictionary = library.square(Vector2i(square.x, square.y), square.z)
		if read.is_empty():
			continue
		for o: Dictionary in read.objects:
			_add({"kind": "object", "key": o.key, "level": square.z, "tile": Vector2i(o.x, o.y), "rot": o.rot,
				"nudge": o.nudge, "yaw": o.yaw, "scale": o.scale})
		for n: Dictionary in read.npcs:
			_add({"kind": "npc", "key": n.key, "level": square.z, "tile": Vector2i(n.x, n.y), "wander": n.wander, "route": []})
	return true

func _add(entry: Dictionary) -> int:
	entry.uid = _next
	entries[_next] = entry
	_next += 1
	return entry.uid

static func square_of(entry: Dictionary) -> Vector3i:
	return Vector3i(floori(entry.tile.x / 64.0), floori(entry.tile.y / 64.0), entry.level)

func catalogue() -> Array:
	return cat.entries

func squares() -> Array[Vector3i]:
	var out: Array[Vector3i] = []
	out.assign(_squares.keys())
	return out

func entry(uid: int) -> Dictionary:
	return entries.get(uid, {}).duplicate(true)

func pick(tile: Vector2i, level: int) -> PackedInt64Array:
	var out := PackedInt64Array()
	for uid: int in entries:
		if entries[uid].tile == tile and entries[uid].level == level:
			out.append(uid)
	return out

func footprint(key: String, tile: Vector2i, rot: int) -> Array[Vector2i]:
	var def := cat.find(key)
	var out: Array[Vector2i] = []
	for dx in int(def.get("width", 1)):
		for dy in int(def.get("length", 1)):
			out.append(tile + [Vector2i(dx, dy), Vector2i(-dy, dx), Vector2i(-dx, -dy), Vector2i(dy, -dx)][posmod(rot, 4)])
	return out

func loose_limits(key: String) -> Dictionary:
	var def := cat.find(key)
	if def.get("wall", false):
		return {"nudge": 0, "yaw": 0, "scale_min": 100, "scale_max": 100}
	if not def.get("blocks_walk", false):
		return {"nudge": 50, "yaw": 45, "scale_min": 50, "scale_max": 200}
	return {"nudge": 20, "yaw": 15, "scale_min": 90, "scale_max": 115}

func vars() -> PackedStringArray:
	return PackedStringArray(["var.crossing", "var.coke_jobs", "var.mara_errand"])

func begin(label: String) -> void:
	_open = true
	_label = label
	_undo.append([label, entries.duplicate(true)])

func commit() -> void:
	_open = false

func cancel() -> Dictionary:
	_open = false
	return undo()

func _step(label: String) -> void:
	if not _open:
		_undo.append([label, entries.duplicate(true)])

func _delta(removed: Array, added: Array, error := "") -> Dictionary:
	var by := {}
	for e: Dictionary in added:
		var part := _part(by, square_of(e))
		part.added.append(e.duplicate(true))
		part.removed.append(e.uid)
		_dirty[square_of(e)] = true
	for e: Dictionary in removed:
		_part(by, square_of(e)).removed.append(e.uid)
		_dirty[square_of(e)] = true
	return {"ok": error.is_empty(), "error": error, "squares": by.values(), "zones": false, "backup": ""}

static func _part(by: Dictionary, square: Vector3i) -> Dictionary:
	if not by.has(square):
		by[square] = {"square": square, "added": [], "removed": PackedInt64Array(), "ground": false, "heights": false}
	return by[square]

func place(list: Array) -> Dictionary:
	_step("Place")
	var added: Array = []
	for e: Dictionary in list:
		added.append(entries[_add(e.duplicate(true))])
	return _delta([], added)

func erase(uids: PackedInt64Array) -> Dictionary:
	_step("Delete")
	var removed: Array = []
	for uid: int in uids:
		if entries.has(uid):
			removed.append(entries[uid])
			entries.erase(uid)
	return _delta(removed, [])

func set_fields(uid: int, fields: Dictionary) -> Dictionary:
	if not entries.has(uid):
		return _delta([], [], "no such entry")
	_step("Change")
	var e: Dictionary = entries[uid]
	for field: String in fields:
		if fields[field] == null:
			e.erase(field)
		else:
			e[field] = fields[field]
	return _delta([], [e])

func move_by(uids: PackedInt64Array, by: Vector2i, level_by: int) -> Dictionary:
	_step("Move")
	var moved: Array = []
	for uid: int in uids:
		entries[uid].tile += by
		entries[uid].level += level_by
		moved.append(entries[uid])
	return _delta([], moved)

func rotate(uids: PackedInt64Array, turns: int, pivot2: Vector2i) -> Dictionary:
	_step("Turn")
	var moved: Array = []
	for uid: int in uids:
		var e: Dictionary = entries[uid]
		var at: Vector2i = e.tile * 2 + Vector2i.ONE - pivot2
		for _turn in posmod(turns, 4):
			at = Vector2i(-at.y, at.x)
		e.tile = (at + pivot2 - Vector2i.ONE) / 2
		if e.has("rot"):
			e.rot = posmod(e.rot + turns, 4)
		moved.append(e)
	return _delta([], moved)

func replace_key(from: String, to: String, uids: PackedInt64Array) -> Dictionary:
	_step("Replace")
	var changed: Array = []
	for uid: int in entries:
		if entries[uid].key == from and (uids.is_empty() or uids.has(uid)):
			entries[uid].key = to
			changed.append(entries[uid])
	return _delta([], changed)

func copy(uids: PackedInt64Array, rect: Rect2i, level: int, _with_ground: bool) -> Dictionary:
	var out := {"name": "", "size": [rect.size.x, rect.size.y], "objects": [], "npcs": [], "items": [], "ground": []}
	for uid: int in uids:
		var e: Dictionary = entries[uid].duplicate(true)
		if e.level != level:
			continue
		var made := {"key": e.key, "dx": e.tile.x - rect.position.x, "dy": e.tile.y - rect.position.y}
		for field: String in ["rot", "nudge", "yaw", "scale", "wander", "var", "from", "until"]:
			if e.has(field):
				made[field] = e[field]
		out[e.kind + "s"].append(made)
	return out

func create_square(square: Vector2i, level: int) -> Dictionary:
	return create_region(Rect2i(square, Vector2i.ONE), level, "g")

func create_region(rect: Rect2i, level: int, _surface: String) -> Dictionary:
	var made: Array = []
	for x in rect.size.x:
		for y in rect.size.y:
			var square := Vector3i(rect.position.x + x, rect.position.y + y, level)
			if not _squares.has(square):
				_squares[square] = true
				_dirty[square] = true
				made.append({"square": square, "added": [], "removed": PackedInt64Array(), "ground": true, "heights": false})
	return {"ok": not made.is_empty(), "error": "" if not made.is_empty() else "those squares exist", "squares": made,
		"zones": false, "backup": ""}

## A few things that are wrong or worth a look, so the list has something to show.
func problems() -> Array:
	var out: Array = []
	for uid: int in entries:
		var e: Dictionary = entries[uid]
		if e.has("from") and e.has("until") and e.from >= e.until:
			out.append(_problem("error", "bad_range", "%s: from %d is not below until %d" % [e.key, e.from, e.until], e))
		if e.kind == "object" and e.key == "object.ladder_up":
			out.append(_problem("warning", "no_partner", "ladder_up has no ladder_down above it", e))
		if out.size() > 40:
			break
	return out

static func _problem(severity: String, code: String, message: String, e: Dictionary) -> Dictionary:
	return {"severity": severity, "code": code, "message": message, "square": square_of(e), "tile": e.tile, "uid": e.uid}

func zones_dirty() -> bool:
	return false

func discard_changes() -> Dictionary:
	return {"ok": true, "error": "", "squares": [], "zones": false, "backup": ""}

func dirty() -> Array[Vector3i]:
	var out: Array[Vector3i] = []
	out.assign(_dirty.keys())
	return out

func changed_on_disk() -> Array[Vector3i]:
	var out: Array[Vector3i] = []
	if save_result == "conflicts":
		out.append(Vector3i(0, 0, 0))
	return out

func reload_from_disk(_which: Array[Vector3i]) -> Dictionary:
	_dirty.clear()
	save_result = ""
	return {"ok": true, "error": "", "squares": [], "zones": false, "backup": "user://editor_recovery/before_reload"}

func save(force: bool) -> Dictionary:
	if save_result == "conflicts":
		return {"ok": false, "written": PackedStringArray(), "error": "0_0.toml changed on disk", "problems": [],
			"conflicts": PackedStringArray(["0_0.toml"])}
	if save_result == "errors" and not force:
		return {"ok": false, "written": PackedStringArray(), "error": "the maps have errors",
			"problems": [{"severity": "error", "code": "overlap", "message": "two things on one tile", "square": Vector3i.ZERO,
				"tile": Vector2i(20, 20), "uid": 0}], "conflicts": PackedStringArray()}
	var written := PackedStringArray()
	for square: Vector3i in _dirty:
		written.append("%d_%d.toml" % [square.x, square.y])
	_dirty.clear()
	saved += 1
	return {"ok": true, "written": written, "error": "", "problems": [], "conflicts": PackedStringArray()}

func save_over() -> Dictionary:
	save_result = ""
	var result := save(true)
	result.backup = "user://editor_recovery/before_save_over"
	return result

func set_recovery_dir(_path: String) -> void:
	pass

func recovery() -> Dictionary:
	return recovery_offer

func recover() -> Dictionary:
	recovery_offer = {}
	return {"ok": true, "error": "", "squares": [], "zones": false, "backup": ""}

func discard_recovery() -> void:
	recovery_offer = {}

func undo() -> Dictionary:
	if _undo.is_empty():
		return _delta([], [], "nothing to undo")
	var before: Array = _undo.pop_back()
	entries = before[1]
	return {"ok": true, "error": "", "squares": [], "zones": false, "backup": ""}

func undo_label() -> String:
	return "" if _undo.is_empty() else _undo.back()[0]
