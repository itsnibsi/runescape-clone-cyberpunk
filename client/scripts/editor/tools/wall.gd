extends "res://scripts/editor/tools/tool.gd"
## Drag between tile corners for a run of wall or, across both ways, a room; click an edge to put one piece there (a door
## replaces the wall it lands on). `X` erases the same way.

var key_chosen := ""
var _from := Vector2i.ZERO
var _from_point := Vector2.ZERO
var _down := false

func wall_key() -> String:
	var held: String = state.brush.get("key", "")
	if mode.definition(held).get("wall", false):
		key_chosen = held
	if key_chosen.is_empty():
		for entry: Dictionary in doc.catalogue():
			if entry.get("wall", false) and (key_chosen.is_empty() or entry.key == "object.grey_room_wall"):
				key_chosen = entry.key
	return key_chosen

func _corner() -> Vector2i:
	return Vector2i(mode.point.round())

func _end() -> Vector2i:
	return Grid.axis_end(_from, _corner()) if Input.is_key_pressed(KEY_SHIFT) else _corner()

## Whether the press has become a drag.
func _dragged() -> bool:
	return _down and mode.point.distance_to(_from_point) >= 0.6 and _end() != _from

## The edges a release now would fill.
func _edges() -> Array:
	return Grid.wall_edges(_from, _end()) if _dragged() else [Grid.nearest_edge(mode.point)]

func press(_event: InputEventMouseButton) -> void:
	_down = true
	_from = _corner()
	_from_point = mode.point

func release() -> void:
	if not _down:
		return
	var edges := _edges()
	var dragged := _dragged()
	var to := _end()
	_down = false
	if mode.erasing():
		_erase(edges)
		return
	var key := wall_key()
	if key.is_empty():
		state.say("There is no wall in the catalogue", true)
		return
	var done := false
	if not dragged:
		var piece := {"kind": "object", "key": key, "level": state.level, "tile": edges[0][0], "rot": edges[0][1]}
		piece.merge(condition())
		done = state.apply(doc.place([piece]))
	elif _from.x == to.x or _from.y == to.y:
		done = _run("Wall", func() -> Dictionary: return doc.wall_line(key, _from, to, state.level))
	else:
		done = _run("Room", func() -> Dictionary: return doc.wall_room(key, Rect2i(_from.min(to), (to - _from).abs()), state.level))
	if done:
		mode.used_brush({"type": "entry", "kind": "object", "key": key, "rot": 0})

## A run of walls as one undo step, with the brush's stage condition on each piece.
func _run(label: String, build: Callable) -> bool:
	var wanted := condition()
	if wanted.is_empty():
		return state.apply(build.call())
	return state.edit(label, func() -> Dictionary:
		var delta: Dictionary = build.call()
		if not delta.ok:
			return delta
		var squares: Array = delta.squares.duplicate()
		for square: Dictionary in delta.squares:
			for entry: Dictionary in square.added:
				squares.append_array(doc.set_fields(entry.uid, wanted).squares)
		delta.squares = squares
		return delta)

func _erase(edges: Array) -> void:
	var found := PackedInt64Array()
	for edge: Array in edges:
		for side: Array in [edge, [edge[0] + Grid.EDGE_STEP[edge[1]], (edge[1] + 2) % 4]]:
			for uid: int in doc.pick(side[0], state.level):
				var entry: Dictionary = doc.entry(uid)
				if mode.definition(entry.key).get("wall", false) and entry.tile == side[0] and entry.rot == side[1] and not found.has(uid):
					found.append(uid)
	if not found.is_empty():
		state.apply(doc.erase(found))

func draw(g: Gizmos, ghosts: Array) -> void:
	if not mode.cursor_ok:
		return
	var key := wall_key()
	var color := Gizmos.BAD if mode.erasing() else Gizmos.WALL
	g.pin(Vector2(_corner()), color, 0.15)
	var entries := []
	for edge: Array in _edges().slice(0, 300):
		g.wall_edge(edge[0], edge[1], color)
		entries.append({"kind": "object", "key": key, "level": state.level, "tile": edge[0], "rot": edge[1],
			"nudge": Vector2i.ZERO, "yaw": 0, "scale": 100})
	if not mode.erasing() and not key.is_empty():
		var twins: Array = doc.mirrored(entries)
		for twin: Dictionary in twins:
			g.wall_edge(twin.tile, twin.rot, Color(color, 0.6))
		for entry: Dictionary in entries + twins:
			ghosts.append(ghost(entry, true))
	if _dragged():
		readout(g, Rect2i(_from.min(_end()), (_end() - _from).abs()))

func hint() -> String:
	if mode.erasing():
		return "Click an edge or drag along walls to erase them."
	return "%s.  Drag: wall or room (Shift: straight).  Click an edge: one piece.  X: erase." % mode.definition(wall_key()).get("name", "No wall")

func options() -> Control:
	var row := HBoxContainer.new()
	row.add_child(Kit.label("Pick a wall or door in the palette, then drag."))
	row.add_child(mode.lower_walls_check())
	return row

func cancel() -> bool:
	var had := _down
	_down = false
	return had
