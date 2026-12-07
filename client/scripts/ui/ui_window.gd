extends Control
## One frame on screen: the shared panel, a row of tabs when windows share it, the front window's content, and the
## handle, cross and grip shown while editing. It draws and reports presses; `window_manager.gd` decides.
##
## Everything is placed by hand rather than by containers, so rects are right as soon as they are set.

signal handle_pressed(at: Vector2)
signal grip_pressed(at: Vector2)
signal close_pressed
signal tab_pressed(id: String, at: Vector2)

const UiTheme := preload("res://scripts/ui/ui_theme.gd")

## From the window's edge to its content.
const PADDING := UiTheme.BEZEL + 2.0
const TAB_HEIGHT := 22.0
const HANDLE := Vector2(44.0, 20.0)
const CROSS := Vector2(22.0, 20.0)
const GRIP := Vector2(18.0, 18.0)

## Where the windows' contents go; the manager parents them here.
var body := Control.new()
## The id of the window in front.
var active := ""

var _tab_row := Control.new()
var _tabs: Array = []  # ids, as built
var _handle := Control.new()
var _cross := Control.new()
var _grip := Control.new()
var _editing := false
var _closable := true
var _panel: StyleBox

func _init() -> void:
	# `PASS` and accepted clicks: nothing reaches the world, while a camera drag crossing a window carries on.
	mouse_filter = Control.MOUSE_FILTER_PASS
	body.mouse_filter = Control.MOUSE_FILTER_PASS
	body.clip_contents = true
	add_child(body)
	_tab_row.mouse_filter = Control.MOUSE_FILTER_PASS
	_tab_row.clip_contents = true
	add_child(_tab_row)
	for control: Array in [[_handle, _draw_handle, handle_pressed], [_cross, _draw_cross, null], [_grip, _draw_grip, grip_pressed]]:
		var part: Control = control[0]
		part.draw.connect(control[1])
		part.visible = false
		add_child(part)
	_handle.gui_input.connect(func(event: InputEvent) -> void:
		if _left_press(_handle, event):
			handle_pressed.emit(event.global_position))
	_grip.gui_input.connect(func(event: InputEvent) -> void:
		if _left_press(_grip, event):
			grip_pressed.emit(event.global_position))
	_cross.gui_input.connect(func(event: InputEvent) -> void:
		if _left_press(_cross, event):
			close_pressed.emit())
	_handle.mouse_default_cursor_shape = Control.CURSOR_MOVE
	_grip.mouse_default_cursor_shape = Control.CURSOR_FDIAGSIZE
	_handle.tooltip_text = "Drag to move, or onto another handle to share it"
	_cross.tooltip_text = "Hide"

func _gui_input(event: InputEvent) -> void:
	if event is InputEventMouseButton:
		accept_event()

func _left_press(part: Control, event: InputEvent) -> bool:
	if not event is InputEventMouseButton:
		return false
	part.accept_event()
	return event.pressed and event.button_index == MOUSE_BUTTON_LEFT

## `tabs` are the shown ids sharing this frame, `titles` their names.
func show_frame(rect: Rect2, tabs: Array, titles: Array, front: String, editing: bool, closable: bool,
		room_above: bool) -> void:
	position = rect.position
	size = rect.size
	active = front
	_editing = editing
	_closable = closable
	if tabs != _tabs:
		_build_tabs(tabs, titles)
	var top := UiTheme.BEZEL - 2.0 + TAB_HEIGHT if tabs.size() > 1 else 0.0
	_tab_row.visible = tabs.size() > 1
	# The tab row sits in the top of the frame; without one the content starts at the padding.
	_tab_row.position = Vector2(UiTheme.BEZEL, UiTheme.BEZEL - 2.0)
	_tab_row.size = Vector2(size.x - UiTheme.BEZEL * 2.0, TAB_HEIGHT)
	var width := floorf(_tab_row.size.x / maxi(tabs.size(), 1))
	for i in _tab_row.get_child_count():
		var tab := _tab_row.get_child(i) as Control
		tab.position = Vector2(i * width, 0.0)
		tab.size = Vector2(width, TAB_HEIGHT)
		tab.queue_redraw()
	var head := top + 4.0 if tabs.size() > 1 else PADDING
	body.position = Vector2(PADDING, head)
	body.size = (size - Vector2(PADDING * 2.0, head + PADDING)).max(Vector2.ZERO)
	# The handle sits above the window, or just inside its top when there is no clear room.
	var width_of_both := HANDLE.x + (CROSS.x if closable else 0.0)
	var left := floorf((size.x - width_of_both) / 2.0)
	var y := -HANDLE.y if room_above else top
	_handle.position = Vector2(left, y)
	_handle.size = HANDLE
	_cross.position = Vector2(left + HANDLE.x, y)
	_cross.size = CROSS
	_grip.position = size - GRIP
	_grip.size = GRIP
	_handle.visible = editing
	_cross.visible = editing and closable
	_grip.visible = editing
	queue_redraw()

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
			_draw_tab(tab, title, id == active))
		tab.gui_input.connect(func(event: InputEvent) -> void:
			if _left_press(tab, event):
				tab_pressed.emit(id, event.global_position))
		_tab_row.add_child(tab)

# ---- rects, on screen; handle, cross and grip also answer while locked, where they would be ----

func handle_rect() -> Rect2:
	return Rect2(position + _handle.position, _handle.size)

func cross_rect() -> Rect2:
	return Rect2(position + _cross.position, _cross.size) if _closable else Rect2()

func grip_rect() -> Rect2:
	return Rect2(position + _grip.position, _grip.size)

func tab_rect(id: String) -> Rect2:
	var i := _tabs.find(id)
	if i < 0 or not _tab_row.visible:
		return Rect2()
	var tab := _tab_row.get_child(i) as Control
	return Rect2(position + _tab_row.position + tab.position, tab.size)

func tab_row_rect() -> Rect2:
	return Rect2(position + _tab_row.position, _tab_row.size) if _tab_row.visible else Rect2()

func content_rect() -> Rect2:
	return Rect2(position + body.position, body.size)

func covers(point: Vector2) -> bool:
	if Rect2(position, size).has_point(point):
		return true
	return _editing and (handle_rect().has_point(point) or cross_rect().has_point(point))

# ---- drawing ----

func _draw() -> void:
	if _panel == null:
		_panel = UiTheme.theme().get_stylebox("panel", "PanelContainer")
	draw_style_box(_panel, Rect2(Vector2.ZERO, size))
	if _editing:
		draw_rect(Rect2(Vector2.ZERO, size).grow(-0.5), UiTheme.AMBER, false, 1.0)

## A raised steel tab; the one in front stands taller and brighter.
func _draw_tab(tab: Control, title: String, front: bool) -> void:
	var rect := Rect2(Vector2(1.0, 0.0 if front else 2.0), Vector2(tab.size.x - 2.0, tab.size.y - (0.0 if front else 2.0)))
	tab.draw_rect(rect, UiTheme.STEEL if front else UiTheme.STEEL.darkened(0.45))
	tab.draw_rect(Rect2(rect.position, Vector2(rect.size.x, 1.0)), Color(1.0, 1.0, 1.0, 0.22 if front else 0.08))
	tab.draw_rect(Rect2(rect.position, Vector2(1.0, rect.size.y)), Color(1.0, 1.0, 1.0, 0.12 if front else 0.05))
	tab.draw_rect(Rect2(Vector2(rect.end.x - 1.0, rect.position.y), Vector2(1.0, rect.size.y)), Color(0.0, 0.0, 0.0, 0.5))
	# A long title in a narrow tab is set smaller rather than cut off.
	var font := get_theme_default_font()
	var points := 12
	while points > 9 and font.get_string_size(title, HORIZONTAL_ALIGNMENT_LEFT, -1, points).x > tab.size.x - 4.0:
		points -= 1
	tab.draw_string(font, Vector2(2.0, 16.0), title, HORIZONTAL_ALIGNMENT_CENTER, tab.size.x - 4.0, points,
		UiTheme.TEXT if front else UiTheme.DIM)

func _draw_handle() -> void:
	_draw_button(_handle)
	for column in 3:
		for row in 2:
			_handle.draw_circle(_handle.size / 2.0 + Vector2((column - 1) * 7.0, (row - 0.5) * 7.0), 2.0, UiTheme.TEXT)

func _draw_cross() -> void:
	_draw_button(_cross)
	var middle := _cross.size / 2.0
	for slant: float in [1.0, -1.0]:
		_cross.draw_line(middle + Vector2(-4.0, -4.0 * slant), middle + Vector2(4.0, 4.0 * slant), UiTheme.TEXT, 2.0, true)

func _draw_grip() -> void:
	_grip.draw_colored_polygon([Vector2(_grip.size.x, 0.0), _grip.size, Vector2(0.0, _grip.size.y)], UiTheme.AMBER)

func _draw_button(on: Control) -> void:
	on.draw_style_box(UiTheme.theme().get_stylebox("normal", "Button"), Rect2(Vector2.ZERO, on.size))
	on.draw_rect(Rect2(Vector2.ZERO, on.size).grow(-0.5), Color(UiTheme.AMBER, 0.7), false, 1.0)
