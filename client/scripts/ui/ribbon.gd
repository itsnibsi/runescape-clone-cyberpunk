extends Control
## The ribbon: a slim row of buttons by the bottom right corner, one for each window that can be put away, and the game
## menu at the end. A button opens its window, brings it to the front if it is behind another, or puts it away if it is
## already in front. It draws and reports presses; `window_manager.gd` decides what they mean and tells it what is open.
##
## The ids it knows, and their order, are `ORDER`; a window that is not registered with the manager gets no button.

signal window_pressed(id: String)
signal lock_pressed
signal menu_pressed

const UiTheme := preload("res://scripts/ui/ui_theme.gd")
const WindowIcons := preload("res://scripts/ui/window_icons.gd")

## Left to right. The windows of the side group follow the messages, as they sit on the screen.
const ORDER := ["messages", "inventory", "equipment", "skills", "character", "abilities", "journal"]
## The padlock, at the right-hand edge after the menu: its picture is `lock` or `unlock`.
const LOCK := "lock"
## The button that opens the game menu (`Esc`), always there, after the windows.
const MENU := "options"
const CELL := Vector2(26.0, 26.0)
## The padlock is a narrower button at the right-hand edge, set off from the rest by a thin line.
const LOCK_WIDTH := 22.0
const ICON := 16.0
## From the screen's right and bottom edges, as the other windows are by default.
const MARGIN := 8.0
## From the frame to the first button.
const PADDING := UiTheme.FRAME

## How a window stands. Closed is put away; behind is open under another tab.
enum Standing { CLOSED, BEHIND, FRONT }

var _entries: Array = []  # {id, title, standing, icon}
var _hot := -1

func _init() -> void:
	mouse_filter = Control.MOUSE_FILTER_STOP
	mouse_default_cursor_shape = Control.CURSOR_POINTING_HAND
	mouse_exited.connect(func() -> void:
		_hot = -1
		queue_redraw())

## `windows` is `[{id, title, standing}]` in the order to show; the menu button and then the padlock (lit when `locked`)
## are added after them, so a screen with nothing to open still has its menu.
func show_windows(windows: Array, locked := false) -> void:
	var made := windows.duplicate(true)
	made.append({"id": MENU, "title": "Game menu", "standing": Standing.BEHIND})
	made.append({"id": LOCK, "title": "Interface", "standing": Standing.FRONT if locked else Standing.BEHIND,
		"icon": "lock" if locked else "unlock"})
	if made == _entries:
		return
	_entries = made
	size = Vector2(_cell(_entries.size()).x + PADDING, CELL.y + PADDING * 2.0)
	queue_redraw()

## Put the ribbon by the bottom right corner of a screen this size.
func place(screen: Vector2) -> void:
	position = (screen - size - Vector2(MARGIN, MARGIN)).max(Vector2.ZERO).floor()

## The button for `id`, on screen, or an empty rect.
func button_rect(id: String) -> Rect2:
	for i in _entries.size():
		if _entries[i].id == id:
			return Rect2(position + _cell(i), _cell_size(i))
	return Rect2()

## The ids with a button, left to right.
func ids() -> Array:
	return _entries.map(func(entry: Dictionary) -> String: return entry.id)

func standing(id: String) -> int:
	for entry: Dictionary in _entries:
		if entry.id == id:
			return entry.standing
	return Standing.CLOSED

func covers(point: Vector2) -> bool:
	return visible and Rect2(position, size).has_point(point)

## What a click on the button under a screen point does, as words for the pointer's tip: `[text, colour]` parts, or none.
func tip_at(point: Vector2) -> Array:
	var i := _index_at(point - position)
	if i < 0:
		return []
	var entry: Dictionary = _entries[i]
	if entry.id == MENU:
		return [["Open ", UiTheme.TEXT], ["game menu", UiTheme.LABEL]]
	if entry.id == LOCK:
		return [["Unlock " if entry.standing == Standing.FRONT else "Lock ", UiTheme.TEXT], ["interface (Ctrl+L)", UiTheme.LABEL]]
	var verb := "Close " if entry.standing == Standing.FRONT else ("Show " if entry.standing == Standing.BEHIND else "Open ")
	return [[verb, UiTheme.TEXT], [str(entry.title).to_lower(), UiTheme.LABEL]]

func _cell_size(i: int) -> Vector2:
	return Vector2(LOCK_WIDTH if i < _entries.size() and _entries[i].id == LOCK else CELL.x, CELL.y)

## Where button `i` starts, inside the ribbon; `_entries.size()` gives where the last one ends.
func _cell(i: int) -> Vector2:
	var x := PADDING
	for before in i:
		x += _cell_size(before).x
	return Vector2(x, PADDING)

func _index_at(local: Vector2) -> int:
	for i in _entries.size():
		if Rect2(_cell(i), _cell_size(i)).has_point(local):
			return i
	return -1

func _gui_input(event: InputEvent) -> void:
	if event is InputEventMouseMotion:
		var now := _index_at(event.position)
		if now != _hot:
			_hot = now
			queue_redraw()
	elif event is InputEventMouseButton:
		accept_event()  # a click on the ribbon is not a click on the world
		if event.pressed and event.button_index == MOUSE_BUTTON_LEFT:
			var i := _index_at(event.position)
			if i >= 0:
				if _entries[i].id == MENU:
					menu_pressed.emit()
				elif _entries[i].id == LOCK:
					lock_pressed.emit()
				else:
					window_pressed.emit(_entries[i].id)

func _draw() -> void:
	var whole := Rect2(Vector2.ZERO, size)
	draw_style_box(UiTheme.window_shadow(), whole)
	draw_texture_rect(UiTheme.window_body(), whole.grow(-2.0), false)
	draw_style_box(UiTheme.window_frame(), whole)
	for i in _entries.size():
		var entry: Dictionary = _entries[i]
		var cell := Rect2(_cell(i), _cell_size(i))
		if entry.id == LOCK:
			draw_rect(Rect2(cell.position.x - 1.0, cell.position.y + 4.0, 1.0, cell.size.y - 8.0), Color(UiTheme.OUTLINE, 0.9))
		var front: bool = entry.standing == Standing.FRONT
		var hot := i == _hot
		if front or hot:
			draw_rect(cell.grow(-1.0), Color(1.0, 1.0, 1.0, 0.08 if front else 0.05))
		if front:
			draw_rect(Rect2(cell.position.x + 3.0, cell.end.y - 3.0, cell.size.x - 6.0, 2.0), UiTheme.AMBER)
		var color := UiTheme.TEXT if entry.standing != Standing.CLOSED or hot else Color(UiTheme.DIM, 0.55)
		WindowIcons.draw(self, entry.get("icon", entry.id), cell.position + (cell.size - Vector2(ICON, ICON)) / 2.0 - Vector2(0.0, 1.0), ICON, color)
