extends Control
## Owns the interface windows: where they are, dragging, resizing and tabs. The layout itself is plain data
## handled by `layout.gd`; this puts it on screen and reports changes as text to be saved.
##
## Covers the whole screen and ignores the mouse; only the windows take clicks.

const Layout := preload("res://scripts/ui/layout.gd")
const UiWindow := preload("res://scripts/ui/ui_window.gd")
const UiTheme := preload("res://scripts/ui/ui_theme.gd")
const Ribbon := preload("res://scripts/ui/ribbon.gd")

## Default rects are given for this screen and keep their corner on any other: a 1080p screen with the window maximized,
## less about 80 px for the task bar and the title bar.
const REFERENCE := Vector2(1920, 1000)

## The player changed the layout: after a drag is let go, and on tab changes and reset.
signal changed(text: String)
## The game menu button on the ribbon was pressed.
signal menu_requested
## The player locked or unlocked the interface.
signal locked_changed(on: bool)

## What the default rects were drawn for; a test of a smaller screen changes it.
var reference := REFERENCE
var _specs := {}  # id -> {title, content, min, max, home}
var _layout := {"v": Layout.VERSION, "frames": []}
var _frames := Control.new()  # one `UiWindow` per layout frame, in the same order
var _editing := false
var _bar := PanelContainer.new()  # Reset layout and Done, while editing
var _done_button: Button
## The row of window buttons by the bottom right corner.
var ribbon := Ribbon.new()
var _stash := Control.new()  # where the contents of windows put away wait, out of sight
var _click_through := false  # the setting: the Messages window lets clicks by while nobody is chatting
var _chatting := false
var _through_parts := {}  # window id -> the part of it that click-through frees
var _guides := Control.new()  # amber lines where a dragged window's sides lie on another's
var _guide_lines: Array = []
var _readout := PanelContainer.new()  # position and size of the window being dragged
var _readout_text := Label.new()
var _slot_buttons := {}  # layout slot name -> Button, in the edit bar
var _drag := {}  # {kind: "move" | "resize" | "tab", id, from: mouse, rect, before: text, edges when resizing}

func _init() -> void:
	theme = UiTheme.theme()
	mouse_filter = Control.MOUSE_FILTER_IGNORE
	_frames.mouse_filter = Control.MOUSE_FILTER_IGNORE
	_build_bar()
	add_child(_frames)
	_stash.visible = false
	_stash.mouse_filter = Control.MOUSE_FILTER_IGNORE
	add_child(_stash)
	_build_guides()
	add_child(ribbon)
	ribbon.window_pressed.connect(toggle_window)
	ribbon.menu_pressed.connect(menu_requested.emit)

func _build_bar() -> void:
	_bar.set_anchors_preset(Control.PRESET_CENTER_TOP)
	_bar.grow_horizontal = Control.GROW_DIRECTION_BOTH
	_bar.offset_top = 36.0  # below the dev status line
	_bar.visible = false
	var row := HBoxContainer.new()
	row.add_theme_constant_override(&"separation", 8)
	_bar.add_child(row)
	_bar_button(row, "Reset layout", reset)
	_build_slot_buttons(row)
	_done_button = _bar_button(row, "Done", func() -> void: set_editing(false))
	add_child(_bar)

func _bar_button(row: HBoxContainer, text: String, action: Callable) -> Button:
	var button := Button.new()
	button.text = text
	button.focus_mode = Control.FOCUS_NONE
	button.pressed.connect(action)
	row.add_child(button)
	return button

func _ready() -> void:
	set_anchors_and_offsets_preset(Control.PRESET_FULL_RECT)
	resized.connect(_sync)
	_sync()

## Register a window. Windows given the same `default_rect` start out sharing it as tabs.
func add_window(id: String, title: String, content: Control, min_size: Vector2, default_rect: Rect2,
		max_size := Vector2.INF) -> void:
	_specs[id] = {"title": title, "content": content, "min": min_size, "max": max_size, "home": default_rect}
	if content.has_signal(&"height_changed"):
		content.connect(&"height_changed", _sync, CONNECT_DEFERRED)
	_layout = _defaults()
	_sync()

func apply(text: String) -> void:
	_drag = {}
	var mins := {}
	for id: String in _specs:
		mins[id] = _specs[id].min
	_layout = Layout.parse(text, _defaults(), mins)
	_sync()

func serialize() -> String:
	return Layout.serialize(_layout)

## The ability keys on the bar, empty if none were ever chosen.
func bar_slots() -> Array:
	return _layout.get("bar", [])

func set_bar_slots(keys: Array) -> void:
	_layout["bar"] = keys.duplicate()
	changed.emit(serialize())

## The ability keys set to be used automatically.
func auto_keys() -> Array:
	return _layout.get("auto", [])

func set_auto_keys(keys: Array) -> void:
	_layout["auto"] = keys.duplicate()
	changed.emit(serialize())

## The quests pinned to the tracker, by name.
func pins() -> Array:
	return _layout.get("pins", [])

func set_pins(names: Array) -> void:
	if names == pins():
		return
	_layout["pins"] = names.duplicate()
	changed.emit(serialize())

## Windows go back where they started; what is on the ability bar stays, and so does the lock.
func reset() -> void:
	_drag = {}
	var kept_pins := pins()
	var bar := bar_slots()
	var auto := auto_keys()
	var was_locked := locked()
	var slots: Dictionary = _layout.get("slots", {})
	_layout = _defaults()
	if not bar.is_empty():
		_layout["bar"] = bar
	if not auto.is_empty():
		_layout["auto"] = auto
	if not kept_pins.is_empty():
		_layout["pins"] = kept_pins
	if not slots.is_empty():
		_layout["slots"] = slots
	if was_locked:
		_layout["locked"] = true
	_sync()
	changed.emit(serialize())

## Bring a window's tab to the front, opening it first if it was put away.
func show_window(id: String) -> void:
	var before := serialize()
	Layout.reopen(_layout, id)
	Layout.bring_forward(_layout, id)
	_sync()
	_report(before)

## Put a window away. Windows that are fixed pieces of the screen (`Layout.SOLO`) stay.
func close_window(id: String) -> void:
	var before := serialize()
	if _specs.has(id) and Layout.close(_layout, id):
		_sync()
		_report(before)

## What a ribbon button does: open a window that is put away, bring one forward that is behind another, and put away
## one that is already in front.
func toggle_window(id: String) -> void:
	if not _specs.has(id):
		return
	if is_closed(id) or not is_shown(id):
		show_window(id)
	elif not locked():
		close_window(id)

func is_closed(id: String) -> bool:
	return Layout.is_closed(_layout, id)

## Locked, nothing is moved, resized, regrouped or put away by hand, and a window alone in its frame has no title bar.
## The ribbon still opens windows and brings tabs forward.
## Settings > Display: how solid the windows' faces are.
func set_opacity(value: float) -> void:
	UiTheme.set_window_opacity(value)
	for window: Control in _frames.get_children():
		window.queue_redraw()
	ribbon.queue_redraw()

func set_click_through(on: bool) -> void:
	_click_through = on
	_apply_through()

## Told each frame whether chat is open; a window that is see-through while it is not becomes solid when it is.
func set_chatting(on: bool) -> void:
	if on != _chatting:
		_chatting = on
		_apply_through()

## `part` of window `id` is what click-through frees: its other parts and its frame stay solid.
func set_through_part(id: String, part: Control) -> void:
	_through_parts[id] = part
	_apply_through()

func _apply_through() -> void:
	for i in mini(_layout.frames.size(), _frames.get_child_count()):
		var tabs: Array = _layout.frames[i].tabs
		var part: Control = _through_parts.get(tabs[0]) if tabs.size() == 1 else null
		var on := part != null and _click_through and not _chatting and not _editing
		_frames.get_child(i).set_through(on, part if on else null)

func is_through(id: String) -> bool:
	var window := _window(id)
	return window != null and window.is_through()

func locked() -> bool:
	return Layout.is_locked(_layout)

func set_locked(on: bool) -> void:
	if on == locked():
		return
	if on:
		set_editing(false)
		_layout["locked"] = true
	else:
		_layout.erase("locked")
	_sync()
	changed.emit(serialize())
	locked_changed.emit(on)

## Editing means unlocked: asking to edit unlocks.
func set_editing(on: bool) -> void:
	if on:
		set_locked(false)
	if not on:
		_end_drag()
	_editing = on
	_bar.visible = on
	_sync()

func editing() -> bool:
	return _editing

## Whether the interface is under this screen point.
func covers(point: Vector2) -> bool:
	if (_bar.visible and _bar.get_global_rect().has_point(point)) or ribbon.covers(point):
		return true
	return _frames.get_children().any(func(w: Control) -> bool: return w.visible and w.covers(point))

## The window drawn on top at a screen point (its front tab), or "".
func top_at(point: Vector2) -> String:
	var frames := _frames.get_children()
	frames.reverse()
	for window: Control in frames:
		if window.visible and window.covers(point):
			return window.active
	return ""

## What a click at a screen point would do, for the tip beside the pointer: `[text, colour]` parts, or none. Covers the
## ribbon's buttons and the cross on a title bar.
func tip_at(point: Vector2) -> Array:
	var tip := ribbon.tip_at(point)
	if not tip.is_empty():
		return tip
	for window: Control in _frames.get_children():
		if window.visible and window.close_rect().has_point(point):
			return [["Close ", UiTheme.TEXT], [str(_specs[window.active].title).to_lower(), UiTheme.LABEL]]
	return []

## The ribbon's button for a window (`Ribbon.MENU` for the game menu), on screen.
func ribbon_rect(id: String) -> Rect2:
	return ribbon.button_rect(id)

## The cross on a window's title bar, on screen, or an empty rect.
func close_rect(id: String) -> Rect2:
	var window := _window(id)
	return Rect2() if window == null or window.active != id else window.close_rect()

func done_rect() -> Rect2:
	return _done_button.get_global_rect() if _bar.visible else Rect2()

## In front, where it shares a frame.
func is_shown(id: String) -> bool:
	var window := _window(id)
	return window != null and window.active == id

func window_rect(id: String) -> Rect2:
	var window := _window(id)
	return Rect2() if window == null else Rect2(window.position, window.size)

func handle_rect(id: String) -> Rect2:
	var window := _window(id)
	return Rect2() if window == null else window.handle_rect()

## Where the front window's content is drawn.
func content_rect(id: String) -> Rect2:
	var window := _window(id)
	return Rect2() if window == null else window.content_rect()

func resize_rect(id: String, edges: Vector2i) -> Rect2:
	var window := _window(id)
	return Rect2() if window == null else window.resize_rect(edges)

func tabs_labelled(id: String) -> bool:
	var window := _window(id)
	return window != null and window.tabs_labelled()

func tab_rect(id: String) -> Rect2:
	var window := _window(id)
	return Rect2() if window == null else window.tab_rect(id)

# ---- saved arrangements ----

## Whether layout slot `name` ("1" to "3") holds an arrangement.
func slot_saved(name: String) -> bool:
	return _layout.get("slots", {}).has(name)

## Keep the windows as they are now in slot `name`: where they sit, which share tabs and which are put away (not the
## ability bar's contents or the lock).
func save_slot(name: String) -> void:
	if not Layout.SLOTS.has(name):
		return
	var slots: Dictionary = _layout.get("slots", {})
	slots[name] = _arrangement()
	_layout["slots"] = slots
	_refresh_slots()
	changed.emit(serialize())

## Put the windows as slot `name` has them. Returns whether it was saved.
func load_slot(name: String) -> bool:
	if not slot_saved(name):
		return false
	var keep := {}
	for key: String in ["bar", "auto", "locked", "slots"]:
		if _layout.has(key):
			keep[key] = _layout[key]
	var mins := {}
	for id: String in _specs:
		mins[id] = _specs[id].min
	var saved: Dictionary = _layout.slots[name]
	_layout = Layout.parse(JSON.stringify(saved), _defaults(), mins)
	_layout.merge(keep, true)
	_sync()
	changed.emit(serialize())
	return true

func _arrangement() -> Dictionary:
	var out := {"v": Layout.VERSION, "frames": _layout.frames.duplicate(true)}
	if _layout.has("closed"):
		out["closed"] = _layout.closed.duplicate(true)
	return out

func _build_slot_buttons(row: HBoxContainer) -> void:
	var label := Label.new()
	label.text = "Layouts"
	row.add_child(label)
	for name: String in Layout.SLOTS:
		var button := Button.new()
		button.focus_mode = Control.FOCUS_NONE
		button.pressed.connect(func() -> void:
			if not load_slot(name):
				save_slot(name))
		button.gui_input.connect(func(event: InputEvent) -> void:
			if event is InputEventMouseButton and event.pressed and event.button_index == MOUSE_BUTTON_RIGHT:
				button.accept_event()
				save_slot(name))
		row.add_child(button)
		_slot_buttons[name] = button
	_refresh_slots()

func _refresh_slots() -> void:
	for name: String in _slot_buttons:
		var button: Button = _slot_buttons[name]
		var saved := slot_saved(name)
		button.text = "%s %s" % [name, "●" if saved else "○"]
		button.tooltip_text = ("Click to use layout %s; right click to save the windows as they are now over it" if saved \
			else "Click to save the windows as they are now as layout %s") % name

# ---- guides and the readout while dragging ----

func _build_guides() -> void:
	_guides.set_anchors_preset(Control.PRESET_FULL_RECT)
	_guides.mouse_filter = Control.MOUSE_FILTER_IGNORE
	_guides.draw.connect(func() -> void:
		for line: Dictionary in _guide_lines:
			var color := Color(UiTheme.AMBER, 0.2 if line.get("faint", false) else 0.7)
			if line.axis == 0:
				_guides.draw_line(Vector2(line.at, 0.0), Vector2(line.at, size.y), color, 1.0)
			else:
				_guides.draw_line(Vector2(0.0, line.at), Vector2(size.x, line.at), color, 1.0))
	add_child(_guides)
	_readout.theme_type_variation = &"MenuPanel"
	_readout.mouse_filter = Control.MOUSE_FILTER_IGNORE
	_readout_text.theme_type_variation = &"Note"
	_readout_text.add_theme_color_override(&"font_color", UiTheme.AMBER)
	_readout.add_child(_readout_text)
	_readout.visible = false
	add_child(_readout)

## While a window is dragged: lines where its sides lie on the screen's edge or another window's, and its place and size.
func _show_guides(rect: Rect2, id: String, edges: Vector2i) -> void:
	_guide_lines = Layout.guides(rect, _other_rects(id), size, edges)
	# The middle of the game view is always marked, faintly until something lines up with it.
	for axis in 2:
		if not _guide_lines.any(func(g: Dictionary) -> bool: return g.axis == axis and g.at == size[axis] / 2.0):
			_guide_lines.append({"axis": axis, "at": size[axis] / 2.0, "faint": true})
	_guides.queue_redraw()
	_readout_text.text = "%d, %d   %d × %d" % [rect.position.x, rect.position.y, rect.size.x, rect.size.y]
	_readout.visible = true
	_readout.size = _readout.get_combined_minimum_size()
	_readout.position = (rect.position - Vector2(0.0, _readout.size.y + 4.0)).clamp(Vector2.ZERO, (size - _readout.size).max(Vector2.ZERO))

## The lines now showing, as `{axis, at}`, for tests.
func guide_lines() -> Array:
	return _guide_lines

func readout_text() -> String:
	return _readout_text.text if _readout.visible else ""

func _clear_guides() -> void:
	_guide_lines = []
	_guides.queue_redraw()
	_readout.visible = false

# ---- drags ----

func _on_handle(window: Control, at: Vector2) -> void:
	if _editing:
		_start_drag("move", window.active, at)

func _on_resize(window: Control, edges: Vector2i, at: Vector2) -> void:
	if not locked():
		_start_drag("resize", window.active, at)
		_drag.edges = edges

## The title bar of a window alone in its frame: unlocked, it moves the window.
func _on_title(window: Control, at: Vector2) -> void:
	if not locked():
		_start_drag("move", window.active, at)

func _on_tab(id: String, at: Vector2) -> void:
	var before := serialize()
	Layout.frame_of(_layout, id).active = id
	_sync()
	if not locked():
		_start_drag("tab", id, at)
		_drag.before = before
	else:
		_report(before)

func _start_drag(kind: String, id: String, at: Vector2) -> void:
	_drag = {"kind": kind, "id": id, "from": at, "rect": window_rect(id), "before": serialize(),
		"height": Layout.frame_of(_layout, id).h}
	# What is being dragged goes on top.
	var frame := Layout.frame_of(_layout, id)
	_layout.frames.erase(frame)
	_layout.frames.append(frame)
	_sync()
	_drag.top = serialize()

func _input(event: InputEvent) -> void:
	if _drag.is_empty():
		return
	if event is InputEventMouseMotion:
		# A release the game never saw (focus lost, say) must not leave the window stuck to the mouse.
		if event.button_mask & MOUSE_BUTTON_MASK_LEFT == 0:
			_end_drag()
		else:
			_drag_to(event.position, event.alt_pressed)
	elif event is InputEventMouseButton and event.button_index == MOUSE_BUTTON_LEFT and not event.pressed:
		_end_drag(event.position)

func _notification(what: int) -> void:
	if what == NOTIFICATION_APPLICATION_FOCUS_OUT or what == NOTIFICATION_WM_WINDOW_FOCUS_OUT:
		_end_drag()

func _drag_to(at: Vector2, free: bool) -> void:
	var delta: Vector2 = at - _drag.from
	var rect: Rect2 = _drag.rect
	var id: String = _drag.id
	match _drag.kind:
		"tab":
			var window := _window(id)
			if window == null or window.tab_row_rect().has_point(at):
				return
			Layout.pull_out(_layout, id, Rect2(rect.position + delta, rect.size), size)
			_sync()
			# From here on it is an ordinary move of the new frame.
			_drag.kind = "move"
			_drag_to(at, free)
			return
		"move":
			rect.position += delta
			if not free:
				rect = Layout.snap_move(rect, _other_rects(id), size)
			rect.position = rect.position.clamp(Vector2.ZERO, (size - rect.size).max(Vector2.ZERO))
		"resize":
			rect = _resized(rect, _drag.edges, delta, id, free)
	if delta == Vector2.ZERO:
		return
	_show_guides(rect, id, _drag.get("edges", Vector2i.ZERO))
	var frame := Layout.frame_of(_layout, id)
	frame.merge(Layout.anchor(rect, size), true)
	if _drag.get("edges", Vector2i.ZERO).y == 0:
		frame.h = maxf(frame.h, _drag.height)  # a window drawn shorter than it may be keeps what it may be
	_sync()

## `from` with the dragged sides moved by `delta`: within the size limits and the screen, the other sides unmoved.
func _resized(from: Rect2, edges: Vector2i, delta: Vector2, id: String, free: bool) -> Rect2:
	var low := from.position + Vector2(delta.x if edges.x < 0 else 0.0, delta.y if edges.y < 0 else 0.0)
	var high := from.end + Vector2(delta.x if edges.x > 0 else 0.0, delta.y if edges.y > 0 else 0.0)
	var rect := Rect2(low, high - low)
	if not free:
		rect = Layout.snap_resize(rect, _other_rects(id), size, edges)
	var limits := _limits(Layout.frame_of(_layout, id))
	for axis in 2:
		if edges[axis] < 0:
			var length := maxf(minf(from.end[axis] - rect.position[axis], minf(limits[1][axis], from.end[axis])), limits[0][axis])
			rect.position[axis] = from.end[axis] - length
			rect.size[axis] = length
		elif edges[axis] > 0:
			var room: float = minf(limits[1][axis], size[axis] - from.position[axis])
			rect.size[axis] = maxf(minf(rect.size[axis], room), limits[0][axis])
			rect.position[axis] = from.position[axis]
		else:
			rect.position[axis] = from.position[axis]
			rect.size[axis] = from.size[axis]
	return rect

## `at` is where the button was let go, if it was: a move let go on another handle makes tabs.
func _end_drag(at: Variant = null) -> void:
	if _drag.is_empty():
		return
	var drag := _drag
	_drag = {}
	_clear_guides()
	if at != null and drag.kind == "move" and serialize() != drag.top:
		for window: Control in _frames.get_children():
			if window.visible and window.active != drag.id and window.handle_rect().has_point(at) \
					and Layout.join(_layout, drag.id, window.active):
				break
	_sync()  # the dragged window counts again when handles are placed
	# Raising alone is not worth saving.
	if serialize() != drag.top or (drag.kind == "tab" and serialize() != drag.before):
		changed.emit(serialize())

func _report(before: String) -> void:
	if serialize() != before:
		changed.emit(serialize())

func _other_rects(id: String) -> Array:
	var own := _window(id)
	return _frames.get_children().filter(func(w: Control) -> bool: return w.visible and w != own) \
		.map(func(w: Control) -> Rect2: return Rect2(w.position, w.size))

# ---- putting the layout on screen ----

func _defaults() -> Dictionary:
	var frames := []
	var homes := {}  # default rect -> frame
	for id: String in _specs:
		var home: Rect2 = _specs[id].home
		if homes.has(home) and not Layout.SOLO.has(id):
			homes[home].tabs.append(id)
			continue
		var frame := Layout.anchor(home, reference)
		frame.tabs = [id]
		frame.active = id
		frames.append(frame)
		if not Layout.SOLO.has(id):
			homes[home] = frame
	return {"v": Layout.VERSION, "frames": frames}

## `[smallest, largest]` for a frame: it must suit every window sharing it.
func _limits(frame: Dictionary) -> Array:
	var smallest := Vector2.ZERO
	var largest := Vector2.INF
	for id: String in frame.tabs:
		smallest = smallest.max(_specs[id].min)
		largest = largest.min(_specs[id].max)
	if _titled(frame):
		smallest.y += UiWindow.BAR_EXTRA
	return [smallest, largest.max(smallest)]

## Whether a frame shows its window's title: one window alone that is not a fixed piece of the screen like the minimap,
## and not while the interface is locked.
func _titled(frame: Dictionary) -> bool:
	return frame.tabs.size() == 1 and not Layout.SOLO.has(frame.tabs[0]) and not locked()

func _window(id: String) -> Control:
	var frames: Array = _layout.frames
	for i in mini(frames.size(), _frames.get_child_count()):
		if frames[i].tabs.has(id):
			return _frames.get_child(i) as Control
	return null

func _sync() -> void:
	if not is_inside_tree():
		return
	while _frames.get_child_count() < _layout.frames.size():
		_frames.add_child(_new_window())
	var rects: Array = _layout.frames.map(_rect_of)
	for i in _layout.frames.size():
		var frame: Dictionary = _layout.frames[i]
		var window := _frames.get_child(i)
		for id: String in frame.tabs:
			var content: Control = _specs[id].content
			if content.get_parent() == null:
				window.body.add_child(content)
				content.set_anchors_and_offsets_preset(Control.PRESET_FULL_RECT)
			elif content.get_parent() != window.body:
				content.reparent(window.body, false)
				content.set_anchors_and_offsets_preset(Control.PRESET_FULL_RECT)
			content.visible = id == frame.active
		window.show_frame(rects[i], frame.tabs, frame.tabs.map(func(id: String) -> String: return _specs[id].title),
			frame.active, _editing, _room_above(i, rects), _titled(frame), _closable(frame), not locked())
	# What is put away waits out of sight, and out of the frames that are about to be freed.
	for id: String in _specs:
		var content: Control = _specs[id].content
		if is_closed(id) and content.get_parent() != _stash:
			if content.get_parent() == null:
				_stash.add_child(content)
			else:
				content.reparent(_stash, false)
	_sync_ribbon()
	# Contents have moved out of any frame left over.
	while _frames.get_child_count() > _layout.frames.size():
		var spare := _frames.get_child(_frames.get_child_count() - 1)
		_frames.remove_child(spare)
		spare.queue_free()
	_apply_through()

## Whether a frame's title bar has a cross: when none of its windows is a fixed piece of the screen, and not while locked.
func _closable(frame: Dictionary) -> bool:
	return not locked() and not frame.tabs.any(func(id: String) -> bool: return Layout.SOLO.has(id))

func _sync_ribbon() -> void:
	var windows := []
	for id: String in Ribbon.ORDER:
		if _specs.has(id):
			var standing := Ribbon.Standing.CLOSED if is_closed(id) \
				else (Ribbon.Standing.FRONT if is_shown(id) else Ribbon.Standing.BEHIND)
			windows.append({"id": id, "title": _specs[id].title, "standing": standing})
	ribbon.show_windows(windows)
	ribbon.place(size)

## Where a frame goes.
func _rect_of(frame: Dictionary) -> Rect2:
	var limits := _limits(frame)
	var wanted := frame.duplicate()
	wanted.w = minf(wanted.w, limits[1].x)
	wanted.h = minf(wanted.h, limits[1].y)
	# Contents that know their height (the tracker) have no empty box under them; the set height is the most they take.
	var content: Control = _specs[frame.tabs[0]].content
	if frame.tabs.size() == 1 and not _editing and _drag.get("kind", "") != "resize" and content.has_method(&"wanted_height"):
		wanted.h = minf(wanted.h, content.wanted_height() + UiWindow.around(_titled(frame)))
	return Layout.place(wanted, size, limits[0])

## Whether a handle above frame `i` would be on screen and clear of other windows, where it cannot be buried. The
## window being dragged is ignored, so the handle it is being dropped on holds still.
func _room_above(i: int, rects: Array) -> bool:
	var rect: Rect2 = rects[i]
	var above := Rect2(rect.position - Vector2(0.0, UiWindow.HANDLE.y), Vector2(rect.size.x, UiWindow.HANDLE.y))
	if above.position.y < 0.0:
		return false
	for other in rects.size():
		if other != i and not _layout.frames[other].tabs.has(_drag.get("id", "")) and above.intersects(rects[other]):
			return false
	return true

func _new_window() -> Control:
	var window := UiWindow.new()
	window.handle_pressed.connect(func(at: Vector2) -> void: _on_handle(window, at))
	window.resize_pressed.connect(func(edges: Vector2i, at: Vector2) -> void: _on_resize(window, edges, at))
	window.tab_pressed.connect(_on_tab)
	window.title_pressed.connect(func(at: Vector2) -> void: _on_title(window, at))
	window.close_pressed.connect(close_window)
	return window
