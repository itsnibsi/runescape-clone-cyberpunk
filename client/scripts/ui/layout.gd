## The window layout as plain data, with no nodes: where each window sits, which share tabs and which are hidden.
##
## A *layout* is `{"v": 1, "frames": [frame], "hidden": [id]}` and a *frame* is
## `{"tabs": [id], "active": id, "corner": 0..3, "x", "y", "w", "h"}`. Corners run top-left, top-right, bottom-left,
## bottom-right, and `x`/`y` are the distance in from that corner, so a window stays by its corner when the screen
## changes size. Every window is in exactly one frame, hidden or not. Later frames are drawn on top.
##
## The saved text comes from the server and may be anything, so `parse` repairs or replaces whatever it must.

const VERSION := 1
const SNAP := 10.0
## Windows that never share a frame.
const SOLO := ["minimap", "strip"]
## Windows that are never hidden: the icon strip is how the others come back.
const ALWAYS_SHOWN := ["strip"]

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

## Pull a window being moved flush with the screen or another window, if a side is within `SNAP` of it.
static func snap_move(rect: Rect2, others: Array, screen: Vector2) -> Rect2:
	for axis in 2:
		var lines := _lines(others, screen, axis)
		rect.position[axis] += _pull([rect.position[axis], rect.end[axis]], lines)
	return rect

## The same for the bottom-right corner of a window being resized.
static func snap_resize(rect: Rect2, others: Array, screen: Vector2) -> Rect2:
	for axis in 2:
		rect.size[axis] += _pull([rect.end[axis]], _lines(others, screen, axis))
	return rect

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

	var hidden := []
	if data.get("hidden") is Array:
		for id: Variant in data.hidden:
			if id is String and not ALWAYS_SHOWN.has(id) and not hidden.has(id) \
					and frames.any(func(f: Dictionary) -> bool: return f.tabs.has(id)):
				hidden.append(id)
	var layout := {"v": VERSION, "frames": frames, "hidden": hidden}
	for frame: Dictionary in frames:
		_settle(layout, frame)
	return layout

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
	layout.hidden.erase(id)
	_raise(layout, to)
	return true

## Give a tabbed window a frame of its own at `at`.
static func pull_out(layout: Dictionary, id: String, at: Rect2, screen: Vector2) -> void:
	var from := frame_of(layout, id)
	if from.is_empty() or from.tabs.size() < 2:
		return
	from.tabs.erase(id)
	_settle(layout, from)
	var frame := anchor(at, screen)
	frame.tabs = [id]
	frame.active = id
	layout.frames.append(frame)

## What a click on a window's icon does: show it, else bring its tab forward, else hide it.
static func toggle(layout: Dictionary, id: String) -> void:
	var frame := frame_of(layout, id)
	if frame.is_empty():
		return
	if layout.hidden.has(id) or frame.active != id:
		layout.hidden.erase(id)
		frame.active = id
		_raise(layout, frame)
	elif not ALWAYS_SHOWN.has(id):
		layout.hidden.append(id)
		_settle(layout, frame)

static func _raise(layout: Dictionary, frame: Dictionary) -> void:
	layout.frames.erase(frame)
	layout.frames.append(frame)

## Keep the front tab one that exists and, if any is, one that is shown.
static func _settle(layout: Dictionary, frame: Dictionary) -> void:
	if frame.tabs.has(frame.active) and not layout.hidden.has(frame.active):
		return
	for id: String in frame.tabs:
		if not layout.hidden.has(id):
			frame.active = id
			return
	if not frame.tabs.has(frame.active):
		frame.active = frame.tabs[0]
