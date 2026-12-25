## The window layout as plain data, with no nodes: where each window sits and which share tabs.
##
## A *layout* is `{"v": 1, "frames": [frame]}` and a *frame* is
## `{"tabs": [id], "active": id, "corner": 0..3, "x", "y", "w", "h"}`. Corners run top-left, top-right, bottom-left,
## bottom-right, and `x`/`y` are the distance in from that corner, so a window stays by its corner when the screen
## changes size. Every window is in exactly one frame, or is *closed*. Later frames are drawn on top. A layout may also hold
## `bar`, the ability keys on the ability bar by slot; `closed`, `{id: {corner, x, y, w, h, with}}`, the windows put
## away (by the ribbon or a title bar's cross), each with the frame it left and a window it shared that frame with
## (`SOLO` windows cannot be closed); and `pins`, the names of the quests pinned to the tracker; and `locked`, true when the arrangement is frozen: nothing is moved, resized,
## regrouped or put away by hand, and a window alone in a frame loses its title bar. (`hidden`, an older key, is
## ignored: such layouts show everything.)
##
## The saved text comes from the server and may be anything, so `parse` repairs or replaces whatever it must.

const VERSION := 1
const SNAP := 10.0
## Named arrangements saved beside the live one (slots "1" to "3"), each just `frames` and `closed`.
const SLOTS := ["1", "2", "3"]
## Windows that never share a frame.
const SOLO := ["minimap", "vitals"]

static func anchor(rect: Rect2, screen: Vector2) -> Dictionary:
	var centre := rect.get_center()
	var right := centre.x > screen.x / 2.0
	var bottom := centre.y > screen.y / 2.0
	return {
		"corner": int(right) + 2 * int(bottom),
		"x": roundf(screen.x - rect.end.x if right else rect.position.x),
		"y": roundf(screen.y - rect.end.y if bottom else rect.position.y),
		"w": roundf(rect.size.x),
		"h": roundf(rect.size.y),
	}

## Where a frame goes on this screen: at least its minimum size, and inside the screen. The frame is not changed.
static func place(frame: Dictionary, screen: Vector2, min_size: Vector2) -> Rect2:
	var size := Vector2(frame.w, frame.h).max(min_size).min(screen)
	var corner := int(frame.corner)
	var at := Vector2(
		screen.x - frame.x - size.x if corner % 2 == 1 else float(frame.x),
		screen.y - frame.y - size.y if corner >= 2 else float(frame.y))
	return Rect2(at.clamp(Vector2.ZERO, screen - size), size)

## Pull a window being moved flush with the screen or another window, if a side is within `SNAP` of it, or its middle onto
## the middle of the screen.
static func snap_move(rect: Rect2, others: Array, screen: Vector2) -> Rect2:
	for axis in 2:
		var lines := _lines(others, screen, axis)
		var shift := _pull([rect.position[axis], rect.end[axis]], lines)
		if shift == 0.0:  # no side caught anything: the window's own middle may catch the screen's
			shift = _pull([rect.get_center()[axis]], [screen[axis] / 2.0])
		rect.position[axis] += shift
	return rect

## The same for the sides being dragged to resize: `edges` is -1 for left or top, 1 for right or bottom, 0 for neither.
static func snap_resize(rect: Rect2, others: Array, screen: Vector2, edges: Vector2i) -> Rect2:
	for axis in 2:
		if edges[axis] > 0:
			rect.size[axis] += _pull([rect.end[axis]], _lines(others, screen, axis))
		elif edges[axis] < 0:
			var shift := _pull([rect.position[axis]], _lines(others, screen, axis))
			rect.position[axis] += shift
			rect.size[axis] -= shift
	return rect

## The lines a rect's sides lie on after snapping, as `{axis, at}`: the screen's edges and the sides of `others`. `edges`
## limits it to the sides being dragged when resizing (`Vector2i.ZERO` means every side).
static func guides(rect: Rect2, others: Array, screen: Vector2, edges := Vector2i.ZERO) -> Array:
	var found := []
	for axis in 2:
		var sides := []
		if edges == Vector2i.ZERO or edges[axis] < 0:
			sides.append(rect.position[axis])
		if edges == Vector2i.ZERO or edges[axis] > 0:
			sides.append(rect.end[axis])
		for side: float in sides:
			for line: float in _lines(others, screen, axis):
				if absf(line - side) < 0.5 and not found.any(func(g: Dictionary) -> bool: return g.axis == axis and g.at == line):
					found.append({"axis": axis, "at": line})
	if edges == Vector2i.ZERO:  # a window's middle on the screen's middle
		for axis in 2:
			if absf(rect.get_center()[axis] - screen[axis] / 2.0) < 0.5 and not found.any(func(g: Dictionary) -> bool: return g.axis == axis and g.at == screen[axis] / 2.0):
				found.append({"axis": axis, "at": screen[axis] / 2.0})
	return found

static func _lines(others: Array, screen: Vector2, axis: int) -> Array:
	var lines := [0.0, screen[axis]]
	for other: Rect2 in others:
		lines.append(other.position[axis])
		lines.append(other.end[axis])
	return lines

## The smallest shift, no bigger than `SNAP`, that puts one of `edges` on one of `lines`.
static func _pull(edges: Array, lines: Array) -> float:
	var best := INF
	for edge: float in edges:
		for line: float in lines:
			if absf(line - edge) < absf(best):
				best = line - edge
	return best if absf(best) <= SNAP else 0.0

static func serialize(layout: Dictionary) -> String:
	return JSON.stringify(layout)

## Read a saved layout. `defaults` names every window that exists; `mins` maps ids to their smallest size.
static func parse(text: String, defaults: Dictionary, mins := {}) -> Dictionary:
	var json := JSON.new()
	if text.is_empty() or json.parse(text) != OK:
		return defaults.duplicate(true)
	var data: Variant = json.data
	if not (data is Dictionary and data.get("v") is float and data.v == VERSION and data.get("frames") is Array):
		return defaults.duplicate(true)

	var missing := {}  # id -> its default frame
	for frame: Dictionary in defaults.frames:
		for id: String in frame.tabs:
			missing[id] = frame
	var frames := []
	for saved: Variant in data.frames:
		if not (saved is Dictionary and saved.get("tabs") is Array):
			continue
		var tabs := []
		for id: Variant in saved.tabs:
			if id is String and missing.has(id) and not tabs.has(id):
				tabs.append(id)
		if tabs.size() > 1:
			tabs = tabs.filter(func(id: String) -> bool: return not SOLO.has(id))
		if tabs.is_empty():
			continue
		var usual: Dictionary = missing[tabs[0]]
		var smallest := Vector2.ZERO
		for id: String in tabs:
			smallest = smallest.max(mins.get(id, Vector2.ZERO))
			missing.erase(id)
		frames.append({
			"tabs": tabs,
			"active": saved.active if saved.get("active") is String and tabs.has(saved.active) else tabs[0],
			"corner": int(clampf(_number(saved.get("corner"), usual.corner), 0, 3)),
			"x": maxf(_number(saved.get("x"), usual.x), 0.0),
			"y": maxf(_number(saved.get("y"), usual.y), 0.0),
			"w": maxf(_number(saved.get("w"), usual.w), smallest.x),
			"h": maxf(_number(saved.get("h"), usual.h), smallest.y),
		})
	var closed := _read_closed(data.get("closed"), missing)
	# Windows the text did not mention join one they usually share tabs with, else come back as they are by default.
	for usual: Dictionary in defaults.frames:
		var tabs: Array = usual.tabs.filter(func(id: String) -> bool: return missing.has(id))
		var mate: Array = frames.filter(func(f: Dictionary) -> bool:
			return f.tabs.any(func(id: String) -> bool: return usual.tabs.has(id)))
		if not tabs.is_empty() and not mate.is_empty():
			mate[0].tabs.append_array(tabs)
			for id: String in tabs:
				mate[0].w = maxf(mate[0].w, mins.get(id, Vector2.ZERO).x)
				mate[0].h = maxf(mate[0].h, mins.get(id, Vector2.ZERO).y)
		elif not tabs.is_empty():
			var frame := usual.duplicate(true)
			frame.tabs = tabs
			frame.active = tabs[0]
			frames.append(frame)

	var out := {"v": VERSION, "frames": frames}
	if not closed.is_empty():
		out["closed"] = closed
	if data.get("locked") is bool and data.locked:
		out["locked"] = true
	var slots := _read_slots(data.get("slots"), defaults, mins)
	if not slots.is_empty():
		out["slots"] = slots
	# The quests pinned to the tracker travel with the layout.
	if data.get("pins") is Array:
		out["pins"] = data.pins.filter(func(name: Variant) -> bool: return name is String).slice(0, 64)
	# Which ability sits in which slot of the bar travels with the layout.
	if data.get("bar") is Array:
		out["bar"] = data.bar.slice(0, 12).map(func(key: Variant) -> String: return key if key is String else "")
	if data.get("auto") is Array:
		out["auto"] = data.auto.filter(func(key: Variant) -> bool: return key is String).slice(0, 12)
	return out

## The saved arrangements that still make sense, each repaired like a layout and cut down to its windows.
static func _read_slots(saved: Variant, defaults: Dictionary, mins: Dictionary) -> Dictionary:
	var slots := {}
	if not saved is Dictionary:
		return slots
	for name: String in SLOTS:
		if saved.get(name) is Dictionary and saved[name].get("frames") is Array:
			var inner := {"v": VERSION, "frames": saved[name].frames}
			if saved[name].get("closed") is Dictionary:
				inner["closed"] = saved[name].closed
			var read := parse(JSON.stringify(inner), defaults, mins)
			slots[name] = {"v": VERSION, "frames": read.frames}
			if read.has("closed"):
				slots[name]["closed"] = read.closed
	return slots

## The valid part of a saved `closed`; those windows leave `missing`, so they are not brought back.
static func _read_closed(saved: Variant, missing: Dictionary) -> Dictionary:
	var closed := {}
	if not saved is Dictionary:
		return closed
	for id: Variant in saved:
		if not (id is String and missing.has(id) and not SOLO.has(id) and saved[id] is Dictionary):
			continue
		var usual: Dictionary = missing[id]
		var entry: Dictionary = saved[id]
		closed[id] = {
			"corner": int(clampf(_number(entry.get("corner"), usual.corner), 0, 3)),
			"x": maxf(_number(entry.get("x"), usual.x), 0.0),
			"y": maxf(_number(entry.get("y"), usual.y), 0.0),
			"w": maxf(_number(entry.get("w"), usual.w), 0.0),
			"h": maxf(_number(entry.get("h"), usual.h), 0.0),
			"with": entry.get("with") if entry.get("with") is String else "",
		}
		missing.erase(id)
	return closed

static func _number(value: Variant, otherwise: float) -> float:
	return value if value is float and is_finite(value) else otherwise

static func frame_of(layout: Dictionary, id: String) -> Dictionary:
	for frame: Dictionary in layout.frames:
		if frame.tabs.has(id):
			return frame
	return {}

## Put `id`, with everything tabbed to it, into the frame of `onto_id`. Returns whether anything changed.
static func join(layout: Dictionary, id: String, onto_id: String) -> bool:
	var from := frame_of(layout, id)
	var to := frame_of(layout, onto_id)
	if from.is_empty() or to.is_empty() or from.tabs.has(onto_id) or SOLO.has(id) or SOLO.has(onto_id):
		return false
	to.tabs.append_array(from.tabs)
	to.active = id
	layout.frames.erase(from)
	_raise(layout, to)
	return true

## Give a tabbed window a frame of its own at `at`.
static func pull_out(layout: Dictionary, id: String, at: Rect2, screen: Vector2) -> void:
	var from := frame_of(layout, id)
	if from.is_empty() or from.tabs.size() < 2:
		return
	from.tabs.erase(id)
	if not from.tabs.has(from.active):
		from.active = from.tabs[0]
	var frame := anchor(at, screen)
	frame.tabs = [id]
	frame.active = id
	layout.frames.append(frame)

## Put a window's tab in front and its frame on top.
static func bring_forward(layout: Dictionary, id: String) -> void:
	var frame := frame_of(layout, id)
	if not frame.is_empty():
		frame.active = id
		_raise(layout, frame)

static func _raise(layout: Dictionary, frame: Dictionary) -> void:
	layout.frames.erase(frame)
	layout.frames.append(frame)

static func is_locked(layout: Dictionary) -> bool:
	return layout.get("locked") is bool and layout.locked

## Whether `id` is put away.
static func is_closed(layout: Dictionary, id: String) -> bool:
	return layout.get("closed", {}).has(id)

## Put a window away, remembering the frame it left. A frame left with no windows goes. Returns whether anything changed.
static func close(layout: Dictionary, id: String) -> bool:
	var frame := frame_of(layout, id)
	if frame.is_empty() or SOLO.has(id):
		return false
	var others: Array = frame.tabs.filter(func(other: String) -> bool: return other != id)
	if not layout.has("closed"):
		layout["closed"] = {}
	layout.closed[id] = {"corner": frame.corner, "x": frame.x, "y": frame.y, "w": frame.w, "h": frame.h,
		"with": "" if others.is_empty() else others[0]}
	frame.tabs = others
	if others.is_empty():
		layout.frames.erase(frame)
	elif frame.active == id:
		frame.active = others[0]
	return true

## Bring a closed window back, in front: into the frame of the window it shared one with if that is showing, else into
## a frame of its own where it was. Returns whether anything changed.
static func reopen(layout: Dictionary, id: String) -> bool:
	if not is_closed(layout, id):
		return false
	var entry: Dictionary = layout.closed[id]
	layout.closed.erase(id)
	if layout.closed.is_empty():
		layout.erase("closed")
	var mate := frame_of(layout, entry.get("with", ""))
	if mate.is_empty():
		layout.frames.append({"tabs": [id], "active": id, "corner": entry.corner, "x": entry.x, "y": entry.y,
			"w": entry.w, "h": entry.h})
	else:
		mate.tabs.append(id)
		bring_forward(layout, id)
	return true
