extends Control
## One frame on screen: the shared panel, a row of tabs when windows share it, the front window's content, and the
## handle (while editing) and resizing edges (while unlocked). It draws and reports presses; `window_manager.gd` decides.
##
## Everything is placed by hand rather than by containers, so rects are right as soon as they are set.

signal handle_pressed(at: Vector2)
## `edges` says which sides: -1 left or top, 1 right or bottom, 0 neither.
signal resize_pressed(edges: Vector2i, at: Vector2)
signal tab_pressed(id: String, at: Vector2)
## The title of a window alone in its frame: a drag from here moves it.
signal title_pressed(at: Vector2)
## The cross on the title bar: put away the window in front.
signal close_pressed(id: String)

const UiTheme := preload("res://scripts/ui/ui_theme.gd")
const WindowIcons := preload("res://scripts/ui/window_icons.gd")

## From the window's edge to its content.
const PADDING := UiTheme.FRAME
const TAB_HEIGHT := 20.0
const HANDLE := Vector2(44.0, 20.0)
## How far in from a side, and from a corner, a drag resizes.
const EDGE := 6.0
const CORNER := 12.0
## Sides first, so that the corners lie over their ends.
const EDGES := [Vector2i(-1, 0), Vector2i(1, 0), Vector2i(0, -1), Vector2i(0, 1),
	Vector2i(-1, -1), Vector2i(1, -1), Vector2i(-1, 1), Vector2i(1, 1)]
## The cross at the right end of the title bar.
const CLOSE_WIDTH := 20.0
const TAB_ICON := 15.0
const TAB_TEXT := 12
## What a window with a title bar gives up to it, over plain padding.
const BAR_EXTRA := UiTheme.BEZEL + TAB_HEIGHT + 4.0 - PADDING

## Where the windows' contents go; the manager parents them here.
var body := Control.new()
## The id of the window in front.
var active := ""

var _tab_row := Control.new()
var _tabs: Array = []  # ids, as built
var _handle := Control.new()
var _sizers := {}  # edges -> Control
var _editing := false
var _labelled := true  # whether the tabs have room for words
var _bar := false  # a row across the top: tabs, or the title of a window alone in its frame
var _alone := false  # the row is one title, not tabs
var _closable := false  # the bar has a cross
var _close := Control.new()
var _through := false
var _hole: Control  # the part of this window that takes no mouse while it is see-through

func _init() -> void:
	# `PASS` and accepted clicks: nothing reaches the world, while a camera drag crossing a window carries on.
	mouse_filter = Control.MOUSE_FILTER_PASS
	body.mouse_filter = Control.MOUSE_FILTER_PASS
	body.clip_contents = true
	add_child(body)
	_tab_row.mouse_filter = Control.MOUSE_FILTER_PASS
	_tab_row.clip_contents = true
	add_child(_tab_row)
	for edges: Vector2i in EDGES:
		var sizer := Control.new()
		sizer.visible = false
		if edges.x == 0:
			sizer.mouse_default_cursor_shape = Control.CURSOR_VSIZE
		elif edges.y == 0:
			sizer.mouse_default_cursor_shape = Control.CURSOR_HSIZE
		else:
			sizer.mouse_default_cursor_shape = Control.CURSOR_FDIAGSIZE if edges.x == edges.y else Control.CURSOR_BDIAGSIZE
		sizer.gui_input.connect(func(event: InputEvent) -> void:
			if _left_press(sizer, event):
				resize_pressed.emit(edges, event.global_position))
		add_child(sizer)
		_sizers[edges] = sizer
	_close.visible = false
	_close.mouse_default_cursor_shape = Control.CURSOR_POINTING_HAND
	_close.draw.connect(_draw_close)
	_close.mouse_entered.connect(_close.queue_redraw)
	_close.mouse_exited.connect(_close.queue_redraw)
	_close.gui_input.connect(func(event: InputEvent) -> void:
		if _left_press(_close, event):
			close_pressed.emit(active))
	add_child(_close)
	_handle.draw.connect(_draw_handle)
	_handle.visible = false
	add_child(_handle)
	_handle.gui_input.connect(func(event: InputEvent) -> void:
		if _left_press(_handle, event):
			handle_pressed.emit(event.global_position))
	_handle.mouse_default_cursor_shape = Control.CURSOR_MOVE
	_handle.tooltip_text = "Drag to move, or onto another handle to share it"

func _gui_input(event: InputEvent) -> void:
	if event is InputEventMouseButton and not _in_hole(get_global_mouse_position()):
		accept_event()

func _left_press(part: Control, event: InputEvent) -> bool:
	if not event is InputEventMouseButton:
		return false
	part.accept_event()
	return event.pressed and event.button_index == MOUSE_BUTTON_LEFT

## `tabs` are the ids sharing this frame, `titles` their names.
## A window alone in its frame shows its title in the bar when `titled`. The bar has a cross when `closable`. When
## `movable` (unlocked) the title bar moves the window and the edges resize it.
func show_frame(rect: Rect2, tabs: Array, titles: Array, front: String, editing: bool, room_above: bool, titled := false,
		closable := false, movable := false) -> void:
	position = rect.position
	size = rect.size
	active = front
	_editing = editing
	if tabs != _tabs:
		_build_tabs(tabs, titles)
	_alone = tabs.size() == 1
	_bar = tabs.size() > 1 or titled
	_closable = _bar and closable
	var top := UiTheme.BEZEL + TAB_HEIGHT if _bar else 0.0
	_tab_row.visible = _bar
	# The tab row sits in the top of the frame; without one the content starts at the padding.
	_tab_row.position = Vector2(UiTheme.BEZEL, UiTheme.BEZEL)
	_tab_row.size = Vector2(size.x - UiTheme.BEZEL * 2.0 - (CLOSE_WIDTH if _closable else 0.0), TAB_HEIGHT)
	_close.visible = _closable and not editing  # the corner grip takes its place while editing
	_close.position = Vector2(size.x - UiTheme.BEZEL - CLOSE_WIDTH, UiTheme.BEZEL)
	_close.size = Vector2(CLOSE_WIDTH, TAB_HEIGHT)
	_close.queue_redraw()
	var width := floorf(_tab_row.size.x / maxi(tabs.size(), 1))
	var font := get_theme_default_font()
	_labelled = _alone or titles.all(func(title: String) -> bool:
		return TAB_ICON + 4.0 + font.get_string_size(title, HORIZONTAL_ALIGNMENT_LEFT, -1, TAB_TEXT).x <= width - 6.0)
	for i in _tab_row.get_child_count():
		var tab := _tab_row.get_child(i) as Control
		tab.tooltip_text = "" if _labelled else str(titles[i])
		tab.mouse_filter = Control.MOUSE_FILTER_STOP
		tab.mouse_default_cursor_shape = Control.CURSOR_MOVE if _alone and movable else Control.CURSOR_ARROW
		tab.position = Vector2(i * width, 0.0)
		tab.size = Vector2(width, TAB_HEIGHT)
		tab.queue_redraw()
	var head := top + 4.0 if _bar else PADDING
	body.position = Vector2(PADDING, head)
	body.size = (size - Vector2(PADDING * 2.0, head + PADDING)).max(Vector2.ZERO)
	# The handle sits above the window, or just inside its top when there is no clear room.
	_handle.position = Vector2(floorf((size.x - HANDLE.x) / 2.0), -HANDLE.y if room_above else maxf(top, EDGE))
	_handle.size = HANDLE
	_handle.visible = editing
	for edges: Vector2i in _sizers:
		var sizer: Control = _sizers[edges]
		var area := _sizer_area(edges)
		sizer.position = area.position
		sizer.size = area.size
		sizer.visible = movable
	queue_redraw()

func _sizer_area(edges: Vector2i) -> Rect2:
	var area := Rect2()
	for axis in 2:
		var corner := edges.x != 0 and edges.y != 0
		var thick := CORNER if corner else EDGE
		if edges[axis] == 0:
			area.position[axis] = CORNER
			area.size[axis] = maxf(size[axis] - CORNER * 2.0, 0.0)
		else:
			area.position[axis] = 0.0 if edges[axis] < 0 else size[axis] - thick
			area.size[axis] = thick
	return area

func _build_tabs(tabs: Array, titles: Array) -> void:
	_tabs = tabs.duplicate()
	for old in _tab_row.get_children():
		_tab_row.remove_child(old)
		old.queue_free()
	for i in tabs.size():
		var id: String = tabs[i]
		var title: String = titles[i]
		var tab := Control.new()
		tab.draw.connect(func() -> void:
			_draw_tab(tab, id, title, id == active))
		tab.gui_input.connect(func(event: InputEvent) -> void:
			if _left_press(tab, event):
				if _alone:
					title_pressed.emit(event.global_position)
				else:
					tab_pressed.emit(id, event.global_position))
		tab.mouse_entered.connect(func() -> void:
			tab.set_meta(&"hot", true)
			tab.queue_redraw())
		tab.mouse_exited.connect(func() -> void:
			tab.set_meta(&"hot", false)
			tab.queue_redraw())
		_tab_row.add_child(tab)

# ---- rects, on screen; the handle and edges also answer while locked, where they would be ----

func handle_rect() -> Rect2:
	return Rect2(position + _handle.position, _handle.size)

func resize_rect(edges: Vector2i) -> Rect2:
	return Rect2(position + _sizers[edges].position, _sizers[edges].size)

func tabs_labelled() -> bool:
	return _labelled

func tab_rect(id: String) -> Rect2:
	var i := _tabs.find(id)
	if i < 0 or not _tab_row.visible:
		return Rect2()
	var tab := _tab_row.get_child(i) as Control
	return Rect2(position + _tab_row.position + tab.position, tab.size)

## The cross on the title bar, on screen, or an empty rect if there is none.
func close_rect() -> Rect2:
	return Rect2(position + _close.position, _close.size) if _close.visible else Rect2()

func tab_row_rect() -> Rect2:
	return Rect2(position + _tab_row.position, _tab_row.size) if _tab_row.visible else Rect2()

func content_rect() -> Rect2:
	return Rect2(position + body.position, body.size)

## While see-through, `part` of this window takes no mouse: clicks, wheel and hover reach what is behind it. The title
## bar, frame and the rest of the content stay solid.
func set_through(on: bool, part: Control = null) -> void:
	if on == _through and (not on or part == _hole):
		return
	if _hole != null and is_instance_valid(_hole):
		_hole.mouse_behavior_recursive = Control.MOUSE_BEHAVIOR_INHERITED
	_through = on and part != null
	_hole = part if _through else null
	if _through:
		_hole.mouse_behavior_recursive = Control.MOUSE_BEHAVIOR_DISABLED

func is_through() -> bool:
	return _through

func _in_hole(point: Vector2) -> bool:
	return _through and is_instance_valid(_hole) and _hole.is_visible_in_tree() and _hole.get_global_rect().has_point(point)

func covers(point: Vector2) -> bool:
	if _in_hole(point):
		return false
	if Rect2(position, size).has_point(point):
		return true
	return _editing and handle_rect().has_point(point)

# ---- drawing ----

func _draw() -> void:
	var whole := Rect2(Vector2.ZERO, size)
	draw_style_box(UiTheme.window_shadow(), whole)
	draw_texture_rect(UiTheme.window_body(), whole.grow(-2.0), false)
	draw_style_box(UiTheme.window_frame(), whole)
	if _bar:
		var strip := Rect2(_tab_row.position, Vector2(size.x - UiTheme.BEZEL * 2.0, TAB_HEIGHT))
		draw_rect(strip, UiTheme.TITLE_BAR)
		draw_rect(Rect2(strip.position + Vector2(0.0, strip.size.y), Vector2(strip.size.x, 1.0)), UiTheme.OUTLINE)
		if _alone:
			# A screw at each end of the title, as on the style tile.
			for x: float in [strip.position.x + 7.0, _tab_row.position.x + _tab_row.size.x - 7.0]:
				draw_circle(Vector2(x, strip.get_center().y), 1.8, UiTheme.STEEL.lightened(0.15))
	if _editing:
		draw_rect(Rect2(Vector2.ZERO, size).grow(-0.5), UiTheme.AMBER, false, 1.0)
		for x: float in [0.0, size.x - 5.0]:
			for y: float in [0.0, size.y - 5.0]:
				draw_rect(Rect2(x, y, 5.0, 5.0), UiTheme.AMBER)

## A tab on the title bar: the one in front is bright with an amber line under it. A window alone shows its title in
## small mono capitals.
func _draw_tab(tab: Control, id: String, title: String, front: bool) -> void:
	if _alone:
		UiTheme.draw_tracked(tab, UiTheme.FONT_SCREEN, Vector2(16.0, 14.0), title.to_upper(), TAB_TEXT, UiTheme.LABEL)
		return
	var hot: bool = tab.get_meta(&"hot", false)
	if front:
		tab.draw_rect(Rect2(1.0, 0.0, tab.size.x - 2.0, tab.size.y), Color(1.0, 1.0, 1.0, 0.07))
		tab.draw_rect(Rect2(1.0, tab.size.y - 2.0, tab.size.x - 2.0, 2.0), UiTheme.AMBER)
	elif hot:
		tab.draw_rect(Rect2(1.0, 0.0, tab.size.x - 2.0, tab.size.y), Color(1.0, 1.0, 1.0, 0.04))
	var color := UiTheme.TEXT if front else (UiTheme.TEXT if hot else UiTheme.DIM)
	var font := get_theme_default_font()
	var words := font.get_string_size(title, HORIZONTAL_ALIGNMENT_LEFT, -1, TAB_TEXT).x + 4.0 if _labelled else 0.0
	var left := floorf((tab.size.x - TAB_ICON - words) / 2.0)
	WindowIcons.draw(tab, id, Vector2(left, floorf((tab.size.y - TAB_ICON) / 2.0) - 1.0), TAB_ICON, color)
	if _labelled:
		tab.draw_string(font, Vector2(left + TAB_ICON + 4.0, 14.0), title, HORIZONTAL_ALIGNMENT_LEFT, -1, TAB_TEXT, color)

func _draw_close() -> void:
	var hot := _close.get_global_rect().has_point(get_global_mouse_position())
	var centre := _close.size / 2.0 - Vector2(0.0, 1.0)
	var color := UiTheme.AMBER if hot else UiTheme.DIM
	for along: Vector2 in [Vector2(1, 1), Vector2(1, -1)]:
		_close.draw_line(centre - along * 3.5, centre + along * 3.5, color, 1.5, true)

func _draw_handle() -> void:
	_draw_button(_handle)
	for column in 3:
		for row in 2:
			_handle.draw_circle(_handle.size / 2.0 + Vector2((column - 1) * 7.0, (row - 0.5) * 7.0), 2.0, UiTheme.TEXT)

func _draw_button(on: Control) -> void:
	on.draw_style_box(UiTheme.theme().get_stylebox("normal", "Button"), Rect2(Vector2.ZERO, on.size))
	on.draw_rect(Rect2(Vector2.ZERO, on.size).grow(-0.5), Color(UiTheme.AMBER, 0.7), false, 1.0)
