extends "res://scripts/editor/tools/tool.gd"
## Safe zones: drag a rectangle to make one, drag a side to resize it, `Del` removes the chosen one.

var chosen := -1
var _from := Vector2i.ZERO
var _side := -1  # the side being dragged, numbered as wall turns are
var _drawing := false

func press(event: InputEventMouseButton) -> void:
	_from = mode.cursor
	_side = -1
	_drawing = false
	var zones: Array = doc.zones()
	for i in zones.size():
		var rect: Rect2i = zones[i].rect
		if not Rect2(rect).grow(0.7).has_point(mode.point):
			continue
		var away := [absf(mode.point.y - rect.end.y), absf(mode.point.x - rect.position.x),
			absf(mode.point.y - rect.position.y), absf(mode.point.x - rect.end.x)]
		if away.min() < 0.7:
			chosen = i
			_side = away.find(away.min())
			return
		if not event.shift_pressed:
			chosen = i
			return
	_drawing = true

func _resized(rect: Rect2i) -> Rect2i:
	var low := rect.position
	var high := rect.end
	var corner := Vector2i(mode.point.round())
	match _side:
		0: high.y = maxi(corner.y, low.y + 1)
		1: low.x = mini(corner.x, high.x - 1)
		2: low.y = mini(corner.y, high.y - 1)
		3: high.x = maxi(corner.x, low.x + 1)
	return Rect2i(low, high - low)

func release() -> void:
	if _drawing:
		_drawing = false
		var index: int = doc.zones().size()
		if state.apply(doc.set_zone(-1, {"kind": "safe", "rect": Grid.rect_between(_from, mode.cursor)})):
			chosen = index
	elif _side >= 0:
		var zone: Dictionary = doc.zones()[chosen]
		var next := _resized(zone.rect)
		if next != zone.rect:
			zone.rect = next
			state.apply(doc.set_zone(chosen, zone))
		_side = -1

func key(event: InputEventKey) -> bool:
	if (event.keycode == KEY_DELETE or event.keycode == KEY_BACKSPACE) and chosen >= 0 and chosen < doc.zones().size():
		state.apply(doc.set_zone(chosen, {}))
		chosen = -1
		return true
	return false

func draw(g: Gizmos, _ghosts: Array) -> void:
	var zones: Array = doc.zones()
	for i in zones.size():
		var rect: Rect2i = zones[i].rect
		if i == chosen and _side >= 0:
			rect = _resized(rect)
			readout(g, rect)
		g.outline(rect, Gizmos.SELECTED if i == chosen else Gizmos.ZONE, 0.1)
		g.label(g.at(Vector2(rect.position) + Vector2(rect.size) / 2.0, 0.6),
			"%s  %d x %d" % [zones[i].kind, rect.size.x, rect.size.y], Gizmos.ZONE)
	if _drawing:
		var made := Grid.rect_between(_from, mode.cursor)
		g.outline(made, Gizmos.ZONE, 0.1)
		readout(g, made)
	elif mode.cursor_ok:
		g.outline(Rect2i(mode.cursor, Vector2i.ONE), Gizmos.ZONE)

func hint() -> String:
	return "Drag: new safe zone.  Drag a side to resize.  Click a zone, then Del to remove it."

func options() -> Control:
	var row := HBoxContainer.new()
	row.add_child(Kit.label("Safe zones cover every level."))
	return row

func cancel() -> bool:
	var had := _drawing or _side >= 0 or chosen >= 0
	_drawing = false
	_side = -1
	chosen = -1
	return had
