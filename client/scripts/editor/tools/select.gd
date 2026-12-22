extends "res://scripts/editor/tools/tool.gd"
## Click, box and `Ctrl`+click to choose; drag to move; with one person chosen, its route stops and wander ring are
## handles. `P` adds stops by clicking. Clicking again on the same spot chooses what is behind; `Alt`+click lists it all.

## Pixels the pointer may stray between two clicks on the same spot, or within one click.
const SAME_SPOT := 6.0

var _drag := ""  # "", "move", "box", "stop", "wander"
var _from := Vector2i.ZERO
var _adding := false
var _stop := -1  # the route stop last pressed
var _routing := false
var _spot := Vector2.INF  # where the last click chose something, and the camera then
var _spot_view := Transform3D()
var _pressed_at := Vector2.INF
var _listing := false  # pressed with `Alt`: letting go lists what is there
var _again := false  # this press is on the same spot: letting go chooses what is behind
var _preview: Variant = null  # the dragged route or wander value

func _person() -> Dictionary:
	if state.selection.size() != 1:
		return {}
	var entry: Dictionary = doc.entry(state.selection[0])
	return entry if entry.get("kind", "") == "npc" else {}

func _middle(tile: Vector2i) -> Vector2:
	return Vector2(tile) + Vector2(0.5, 0.5)

## Whether a click at `screen` would be another on the spot where the one selected thing was chosen.
func _on_spot(screen: Vector2, found: PackedInt64Array) -> bool:
	return state.selection.size() == 1 and _spot.distance_to(screen) <= SAME_SPOT \
		and _spot_view.is_equal_approx(mode.camera.camera.global_transform) and found.has(state.selection[0])

## The one behind the selected thing; after the last, the nearest again.
func _behind(found: PackedInt64Array) -> int:
	return found[(found.find(state.selection[0]) + 1) % found.size()]

func press(event: InputEventMouseButton) -> void:
	_from = mode.cursor
	_drag = ""
	_pressed_at = event.position
	_listing = event.alt_pressed
	var person := _person()
	if _routing and not person.is_empty():
		var route: Array = person.route.duplicate()
		route.append(mode.cursor)
		_set_route(route)
		return
	if not person.is_empty() and person.level == state.level and _press_handle(person):
		return
	_stop = -1
	var found: PackedInt64Array = mode.all_at(event.position)
	_again = _on_spot(event.position, found)
	# The chosen thing stays in hand while pressed, so that one behind another can be dragged too.
	var uid: int = 0 if found.is_empty() else (state.selection[0] if _again else found[0])
	if not _again:
		_spot = event.position
		_spot_view = mode.camera.camera.global_transform
	_adding = event.ctrl_pressed or event.meta_pressed or event.shift_pressed
	if uid == 0:
		_drag = "box"
		return
	if event.ctrl_pressed or event.meta_pressed:
		var next := Array(state.selection)
		if next.has(uid):
			next.erase(uid)
		else:
			next.append(uid)
		state.set_selection(PackedInt64Array(next))
		return
	if not state.selection.has(uid):
		state.set_selection(PackedInt64Array([uid]))
	_drag = "move"

func _press_handle(person: Dictionary) -> bool:
	var route: Array = person.route
	for i in route.size():
		if _middle(route[i]).distance_to(mode.point) < 0.6:
			_stop = i
			_drag = "stop"
			_preview = route.duplicate()
			return true
	for i in route.size():
		if route.size() > 1:
			var a := _middle(route[i])
			var b := _middle(route[(i + 1) % route.size()])
			if a.distance_to(b) > 1.5 and ((a + b) / 2.0).distance_to(mode.point) < 0.6:
				var longer := route.duplicate()
				longer.insert(i + 1, mode.cursor)
				_stop = i + 1
				_drag = "stop"
				_preview = longer
				return true
	if route.is_empty() and _handle(person).distance_to(mode.point) < 0.7:
		_drag = "wander"
		_preview = person.wander
		return true
	return false

## Where the wander ring is taken hold of.
func _handle(person: Dictionary) -> Vector2:
	return _middle(person.tile) + Vector2(person.wander + 0.5, 0)

func motion() -> void:
	match _drag:
		"stop":
			_preview[_stop] = mode.cursor
		"wander":
			var person := _person()
			var away := maxf(absf(mode.point.x - person.tile.x - 0.5), absf(mode.point.y - person.tile.y - 0.5))
			_preview = clampi(roundi(away - 0.5), 0, 16)

func release() -> void:
	var drag := _drag
	_drag = ""
	match drag:
		"move":
			var by: Vector2i = mode.cursor - _from
			if by != Vector2i.ZERO:
				_spot = Vector2.INF
				state.apply(doc.move_by(state.selection, by, 0))
			elif mode.pointer().distance_to(_pressed_at) <= SAME_SPOT:
				var found: PackedInt64Array = mode.all_at(mode.pointer())
				if _listing:
					mode.choose_among(found)
				elif _again and _on_spot(mode.pointer(), found):
					state.set_selection(PackedInt64Array([_behind(found)]))
		"box":
			var found: PackedInt64Array = mode.touchable(doc.in_rect(Grid.rect_between(_from, mode.cursor), state.level, PackedStringArray()))
			if _from == mode.cursor:
				found = PackedInt64Array()
			if _adding:
				var next := Array(state.selection)
				for uid: int in found:
					if not next.has(uid):
						next.append(uid)
				found = PackedInt64Array(next)
			state.set_selection(found)
		"stop":
			_set_route(_preview)
		"wander":
			state.apply(doc.set_fields(state.selection[0], {"wander": _preview}))

func _set_route(route: Array) -> void:
	var stops: Array[Vector2i] = []
	stops.assign(route)
	var fields := {"route": stops}
	if not stops.is_empty():
		fields.wander = 0
	state.apply(doc.set_fields(state.selection[0], fields))

func start_route() -> void:
	if _person().is_empty():
		state.say("Select one person first", true)
		return
	_routing = true
	state.say("Click each stop of the route, then press Enter")

func key(event: InputEventKey) -> bool:
	var person := _person()
	if event.keycode == KEY_P and not person.is_empty():
		start_route()
		return true
	if _routing and (event.keycode == KEY_ENTER or event.keycode == KEY_KP_ENTER):
		_routing = false
		state.say("Route set")
		return true
	if (event.keycode == KEY_DELETE or event.keycode == KEY_BACKSPACE) and _stop >= 0 and not person.is_empty() \
			and _stop < person.route.size():
		var route: Array = person.route.duplicate()
		route.remove_at(_stop)
		_stop = -1
		_set_route(route)
		return true
	return false

func draw(g: Gizmos, ghosts: Array) -> void:
	if state.selection.is_empty():
		_routing = false
	var person := _person()
	if not person.is_empty() and person.level == state.level:
		_draw_route(g, person)
	if _drag == "box":
		var rect := Grid.rect_between(_from, mode.cursor)
		g.outline(rect, Gizmos.SELECTED)
		readout(g, rect)
	elif _drag == "move" and mode.cursor != _from:
		var by: Vector2i = mode.cursor - _from
		var all: Array = []
		for uid: int in state.selection.slice(0, 500):
			var entry: Dictionary = doc.entry(uid)
			entry.tile += by
			if all.size() < 2000:
				all.append_array(doc.footprint(entry.key, entry.tile, entry.get("rot", 0)))
			if ghosts.size() < 300:
				ghosts.append(ghost(entry, true))
		g.region(all, Gizmos.GOOD)
		g.label(g.at(_middle(mode.cursor), 2.0), "%+d, %+d" % [by.x, by.y])
	elif mode.choices.visible:
		var index: int = mode.choices.get_focused_item()
		if index >= 0:
			mode.outline_entry(g, mode.choices.get_item_metadata(index), Gizmos.CURSOR)
	elif mode.hovering and mode.cursor_ok and _drag.is_empty() and not _routing:
		_draw_hover(g)

## Outline and name what a click would choose. On the spot of the last click only a name: an outline would hide the
## thing just chosen.
func _draw_hover(g: Gizmos) -> void:
	var found: PackedInt64Array = mode.all_at(mode.pointer())
	if found.is_empty():
		return
	var again := _on_spot(mode.pointer(), found)
	var uid := _behind(found) if again else found[0]
	if state.selection.has(uid):
		return
	if not again:
		mode.outline_entry(g, uid, Gizmos.CURSOR)
	mode.label_pointer(("Click again: %s" if again else "%s") % mode.name_of(uid))

func _draw_route(g: Gizmos, person: Dictionary) -> void:
	var route: Array = _preview if _drag == "stop" else person.route
	for i in route.size():
		var a := _middle(route[i])
		g.pin(a, Gizmos.SELECTED if i == _stop else Gizmos.ROUTE)
		g.label(g.at(a, 1.0), str(i + 1), Gizmos.ROUTE)
		if route.size() > 1:
			var b := _middle(route[(i + 1) % route.size()])
			g.ground_line(a, b, Gizmos.ROUTE)
			g.pin((a + b) / 2.0, Color(Gizmos.ROUTE, 0.45), 0.12)
	if route.is_empty():
		var reach: int = _preview if _drag == "wander" else person.wander
		g.outline(Rect2i(person.tile - Vector2i.ONE * reach, Vector2i.ONE * (reach * 2 + 1)), Gizmos.ROUTE)
		g.pin(_middle(person.tile) + Vector2(reach + 0.5, 0), Gizmos.ROUTE, 0.3)
		if _drag == "wander":
			g.label(g.at(_middle(person.tile), 2.4), "wander %d" % reach)

func hint() -> String:
	if _routing:
		return "Click: add a route stop.  Enter: done."
	if not _person().is_empty():
		return "Drag to move.  P: draw a route.  Drag the ring's handle to set how far they stroll."
	if state.selection.is_empty():
		return "Click or drag a box to select.  Click again: what is behind.  Alt+click: list.  Ctrl+click adds."
	return "%d selected.  Drag or arrows: move.  R: turn.  Del: delete.  Click again: what is behind.  Alt+click: list." % state.selection.size()

func options() -> Control:
	var row := HBoxContainer.new()
	row.add_child(Kit.button("Turn (R)", "Turn the selection", func() -> void: mode.turn(1)))
	row.add_child(Kit.button("Reflect (Shift+F)", "Copy the selection across the mirror axis", func() -> void: mode.reflect()))
	row.add_child(Kit.button("Stamp (Ctrl+G)", "Save the selection as a stamp", func() -> void: state.stamp_requested.emit()))
	row.add_child(Kit.button("Delete (Del)", "Delete the selection", func() -> void: mode.delete_selection()))
	return row

func cancel() -> bool:
	var had := _drag != "" or _routing
	_drag = ""
	_routing = false
	return had
