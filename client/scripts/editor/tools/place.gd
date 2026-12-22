extends "res://scripts/editor/tools/tool.gd"
## Put down what the brush holds: one with a click, a line or rectangle of them with `Shift`+drag; `X` erases.

var spacing := 1
var _from := Vector2i.ZERO
var _down := false
var _shape := false
var _erasing := false
var _spacing_box: SpinBox
var _spacings := {}  # key -> the spacing it was last set with

## The entries a click or drag would make.
func _entries() -> Array:
	var brush: Dictionary = state.brush
	if brush.is_empty():
		return []
	if brush.type == "clip":
		return doc.clip_entries(brush.clip, _clip_at(), state.level, mode.turns)
	var tiles: Array = [mode.cursor]
	if _down and _shape:
		tiles = _spread(_from, mode.cursor)
	var out := []
	for tile: Vector2i in tiles:
		var entry := {"kind": brush.kind, "key": brush.key, "level": state.level, "tile": tile}
		if brush.kind == "object":
			entry.rot = posmod(int(brush.get("rot", 0)) + mode.turns, 4)
			entry.nudge = brush.get("nudge", Vector2i.ZERO)
			entry.yaw = brush.get("yaw", 0)
			entry.scale = brush.get("scale", 100)
		elif brush.kind == "npc":
			entry.wander = brush.get("wander", 0)
		if brush.kind != "item":
			entry.merge(condition())
		out.append(entry)
	return out

## Every `spacing`th tile of the dragged line, or of the rectangle's rows (its ring when outlined).
func _spread(a: Vector2i, b: Vector2i) -> Array:
	var def: Dictionary = mode.definition(state.brush.get("key", ""))
	var step := maxi(spacing, maxi(def.get("width", 1), 1))
	var rect := Grid.rect_between(a, b)
	if rect.size.x == 1 or rect.size.y == 1:
		return Grid.line(a, b, step)
	var out := []
	var low := rect.position
	var high := rect.end - Vector2i.ONE
	for x in range(low.x, high.x + 1, step):
		for y in range(low.y, high.y + 1, step):
			if mode.filled or x == low.x or y == low.y or x + step > high.x or y + step > high.y:
				out.append(Vector2i(x, y))
	return out

func _clip_size() -> Vector2i:
	var size := Vector2i(int(state.brush.clip.size[0]), int(state.brush.clip.size[1]))
	return Vector2i(size.y, size.x) if mode.turns % 2 == 1 else size

## A clip is held by its middle.
func _clip_at() -> Vector2i:
	return mode.cursor - _clip_size() / 2

func press(event: InputEventMouseButton) -> void:
	_down = true
	_from = mode.cursor
	_shape = event.shift_pressed
	_erasing = mode.erasing()
	if _erasing:
		doc.begin("Erase")
		if not _shape:
			_erase_at(mode.cursor)

func motion() -> void:
	if _down and _erasing and not _shape:
		_erase_at(mode.cursor)

func release() -> void:
	if not _down:
		return
	if _erasing:
		if _shape:
			var uids: PackedInt64Array = mode.touchable(doc.in_rect(Grid.rect_between(_from, mode.cursor), state.level, PackedStringArray()))
			if not uids.is_empty():
				state.apply(doc.erase(uids))
		doc.commit()
	else:
		_place()
	_down = false

func _erase_at(tile: Vector2i) -> void:
	var there: PackedInt64Array = mode.touchable(doc.pick(tile, state.level))
	if not there.is_empty():
		state.apply(doc.erase(PackedInt64Array([there[0]])))

func _place() -> void:
	if state.brush.is_empty():
		state.say("Pick something to place first (press / to search)")
		return
	if state.brush.type == "clip":
		state.apply(doc.stamp(state.brush.clip, _clip_at(), state.level, mode.turns))
		return
	var entries := _entries()
	# In a line or rectangle, what does not fit is left out rather than refusing the lot.
	if entries.size() > 1:
		var why: Array = doc.check_place(entries)
		var fitting := []
		for i in entries.size():
			if i >= why.size() or why[i] == "":
				fitting.append(entries[i])
		if fitting.size() < entries.size():
			state.say("%d of %d did not fit" % [entries.size() - fitting.size(), entries.size()], true)
		entries = fitting
	if not entries.is_empty() and place_entries(entries):
		mode.used_brush(state.brush)

func draw(g: Gizmos, ghosts: Array) -> void:
	if not mode.cursor_ok:
		return
	if mode.erasing():
		var there: PackedInt64Array = mode.touchable(doc.pick(mode.cursor, state.level))
		if _down and _shape:
			g.outline(Grid.rect_between(_from, mode.cursor), Gizmos.BAD)
		elif not there.is_empty():
			mode.outline_entry(g, there[0], Gizmos.BAD)
		return
	var entries := _entries()
	if state.brush.get("type", "") == "clip":
		g.outline(Rect2i(_clip_at(), _clip_size()), Gizmos.CURSOR)
	if entries.is_empty():
		g.outline(Rect2i(mode.cursor, Vector2i.ONE), Gizmos.CURSOR)
		return
	var why: Array = doc.check_place(entries)
	for i in mini(entries.size(), 300):
		_show(g, ghosts, entries[i], i >= why.size() or why[i] == "")
	for twin: Dictionary in doc.mirrored(entries.slice(0, 300)):
		_show(g, ghosts, twin, true)
	if entries.size() == 1 and not why.is_empty() and why[0] != "":
		g.label(g.at(Vector2(entries[0].tile) + Vector2(0.5, 0.5), 2.0), why[0], Gizmos.BAD)
	if _down and _shape:
		readout(g, Grid.rect_between(_from, mode.cursor))

func _show(g: Gizmos, ghosts: Array, entry: Dictionary, ok: bool) -> void:
	var color := Gizmos.GOOD if ok else Gizmos.BAD
	if mode.definition(entry.key).get("wall", false):
		g.wall_edge(entry.tile, entry.get("rot", 0), color)
	else:
		g.region(doc.footprint(entry.key, entry.tile, entry.get("rot", 0)), color, Color(color, 0.12))
	ghosts.append(ghost(entry, ok))

func hint() -> String:
	if mode.erasing():
		return "Click: erase what is here.  Shift+drag: erase a rectangle."
	if state.brush.is_empty():
		return "Pick from the palette (/), or press I over something to pick it up."
	if state.brush.type == "clip":
		return "Click: stamp it.  R: turn.  Esc: drop it."
	return "Click: place.  Shift+drag: line or rectangle ([ ] spacing %d, F %s).  R: turn.  X: erase." % [spacing, "filled" if mode.filled else "outline"]

func set_spacing(to: int) -> void:
	spacing = clampi(to, 1, 16)
	if state.brush.has("key"):
		_spacings[state.brush.key] = spacing
	if _spacing_box != null:
		_spacing_box.set_value_no_signal(spacing)

## Each kind of thing has its own spacing: a row of lamps does not space out the houses picked next.
func brush_changed(brush: Dictionary) -> void:
	spacing = _spacings.get(brush.get("key", ""), 1)
	if _spacing_box != null:
		_spacing_box.set_value_no_signal(spacing)

func options() -> Control:
	var row := HBoxContainer.new()
	row.add_child(Kit.button("Turn (R)", "Turn what is held a quarter turn", func() -> void: mode.turn(1)))
	row.add_child(Kit.label("Spacing"))
	_spacing_box = Kit.spin(1, 16, 1, spacing, func(v: float) -> void: set_spacing(int(v)))
	row.add_child(_spacing_box)
	row.add_child(mode.filled_check())
	return row

func cancel() -> bool:
	if not _down:
		return false
	_down = false
	if _erasing:
		state.apply(doc.cancel())
	return true
