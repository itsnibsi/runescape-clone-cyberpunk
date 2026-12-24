extends "res://scripts/ui/placeholders.gd"
## A grid of items, for the inventory, the bank and shops: fixed slots that flow with the window, and the items in them. Only items can be dragged. It shows what
## the server sent and reports what was clicked. The one thing it does ahead of the server is show a drag where it was
## let go; the server answers every move, so what it says replaces this either way.

const UiTheme := preload("res://scripts/ui/ui_theme.gd")
const ItemCounts := preload("res://scripts/item_counts.gd")
const ItemIcons := preload("res://scripts/ui/item_icons.gd")
const INVENTORY_SLOTS := 28
const CELL := 40.0
## Room for the scroll bar beside the slots.
const BAR := 12.0
## The mouse may wander this far during a click before it counts as a drag.
const DRAG_SLACK := 6.0

## An item was dragged from one slot to another.
signal moved(from: int, to: int)
## A left click: on the item in a slot, or on an empty one.
signal clicked(slot: int)
## A right click on an item.
signal menu_requested(slot: int, at: Vector2)

## A loaded `ContentLibrary`.
var library: RefCounted
var items := {}  # slot -> {item, count}
## The slot lit as being used, or -1.
var selected := -1:
	set(value):
		selected = value
		_grid.queue_redraw()
## Takes no clicks or drags, while the bank has its own copy open.
var locked := false:
	set(value):
		locked = value
		_held = -1
		_dragging = false
		_grid.queue_redraw()

## Nothing can be dragged: a shop's shelf is not the player's to arrange.
var fixed := false
## Every count is written, 1 and 0 too, and what there is none of is faded.
var counts_all := false
## Slots ringed as a warning, filled or not: what was taken out of another player's offer.
var flagged := {}:
	set(value):
		flagged = value
		_grid.queue_redraw()
## Says which slots to fade as out of play here, e.g. what a shop will not buy.
var dim := Callable()
## `func(slot) -> bool`: slots drawn faint without being ruled out, such as what a search does not match.
var fade := Callable()

var _held := -1  # the slot the button went down on
var _from := Vector2.ZERO
var _pointer := Vector2.ZERO
var _dragging := false
var _icons := {}  # item id -> Texture2D or null

func _init(slots := INVENTORY_SLOTS, side := CELL) -> void:
	super(slots, side)
	_grid.mouse_filter = Control.MOUSE_FILTER_PASS
	_grid.gui_input.connect(_on_input)

## `list` is every filled slot, as the server sent it.
func show_items(list: Array) -> void:
	var fresh := {}
	for entry: Dictionary in list:
		fresh[entry.slot] = {"item": entry.item, "count": entry.count}
	if _held >= 0 and fresh.get(_held) != items.get(_held):
		_held = -1  # what was being dragged is no longer there
		_dragging = false
	items = fresh
	_grid.queue_redraw()

## The item's definition, or a stand-in for one the content no longer has.
func info(slot: int) -> Dictionary:
	var def: Dictionary = library.item(items[slot].item) if library != null else {}
	if def.is_empty():
		return {"key": "", "name": "Unknown item", "examine": "No telling what this was.", "model": "", "actions": []}
	return def

func icon_of(slot: int) -> Texture2D:
	if not items.has(slot):
		return null
	var id: int = items[slot].item
	if not _icons.has(id):
		_icons[id] = ItemIcons.of(info(slot).key)
	return _icons[id]

## What is written on a slot: nothing for a single item, shortened for a great many.
func count_text(slot: int) -> String:
	var count: int = items[slot].count if items.has(slot) else 1
	if counts_all and items.has(slot):
		return ItemCounts.short(count)
	return "" if count <= 1 else ItemCounts.short(count)

## Fade every item whose name does not contain what is typed in `search`, and scroll to the first that does. Nothing moves.
func follow(search: LineEdit) -> void:
	fade = func(slot: int) -> bool: return not matches(info(slot).get("name", ""), search.text)
	search.text_changed.connect(func(_text: String) -> void: show_match(search.text))

## Whether an item called `name` is one that `query` is looking for.
static func matches(name: String, query: String) -> bool:
	var wanted := query.strip_edges()
	return wanted.is_empty() or name.containsn(wanted)

func show_match(query: String) -> void:
	refresh()
	if query.strip_edges().is_empty():
		return
	var found := items.keys().filter(func(slot: int) -> bool: return matches(info(slot).get("name", ""), query))
	if not found.is_empty():
		@warning_ignore("integer_division")
		scroll_vertical = int((found.min() / columns()) * cell)

## The slot at a screen point, or -1.
func slot_under(point: Vector2) -> int:
	return _slot_at(point - _grid.global_position) if get_global_rect().has_point(point) else -1

func dragging() -> bool:
	return _dragging

func is_dimmed(slot: int) -> bool:
	return items.has(slot) and (items[slot].count == 0 or (dim.is_valid() and dim.call(slot)))

## Draw again, after what `fade` or `dim` answer has changed.
func refresh() -> void:
	_grid.queue_redraw()

## Where a slot is on screen.
func slot_rect(slot: int) -> Rect2:
	var rect := _local_rect(slot)
	return Rect2(_grid.global_position + rect.position, rect.size)

func _local_rect(slot: int) -> Rect2:
	var across := columns()
	var left := _left(across)
	@warning_ignore("integer_division")
	return Rect2(Vector2(left, 0.0) + Vector2(slot % across, slot / across) * cell, Vector2(cell, cell))

func _slot_at(point: Vector2) -> int:
	for slot in _count:
		if _local_rect(slot).has_point(point):
			return slot
	return -1

func _on_input(event: InputEvent) -> void:
	if locked:
		return
	if event is InputEventMouseMotion:
		_pointer = event.position
		if not fixed and _held >= 0 and items.has(_held) and _pointer.distance_to(_from) > DRAG_SLACK:
			_dragging = true
		if _dragging:
			_grid.queue_redraw()
	elif event is InputEventMouseButton and event.button_index == MOUSE_BUTTON_LEFT:
		_grid.accept_event()
		if event.pressed:
			_held = _slot_at(event.position)
			_from = event.position
		else:
			_release(_slot_at(event.position))
	elif event is InputEventMouseButton and event.button_index == MOUSE_BUTTON_RIGHT:
		_grid.accept_event()
		var slot := _slot_at(event.position)
		if event.pressed and items.has(slot):
			menu_requested.emit(slot, _grid.global_position + event.position)

func _release(over: int) -> void:
	var from := _held
	var dragged := _dragging
	_held = -1
	_dragging = false
	_grid.queue_redraw()
	if dragged:
		if over >= 0 and over != from:
			_show_moved(from, over)
			moved.emit(from, over)
	elif from >= 0 and over == from:
		clicked.emit(from)

## The same swap the server will make.
func _show_moved(from: int, to: int) -> void:
	var taken: Dictionary = items[from]
	if items.has(to):
		items[from] = items[to]
	else:
		items.erase(from)
	items[to] = taken

func _paint() -> void:
	super()
	for slot: int in flagged:
		_grid.draw_style_box(UiTheme.style_box("slot_flagged"), _local_rect(slot).grow(-GAP))
	for slot: int in items:
		var rect := _local_rect(slot)
		if slot == selected:
			_grid.draw_style_box(UiTheme.style_box("slot_selected"), rect.grow(1.0 - GAP))
		if _dragging and slot == _held:
			# Where it came from stays outlined while the icon follows the pointer.
			_grid.draw_style_box(UiTheme.style_box("drag_source"), rect.grow(-GAP))
			continue
		_draw_item(slot, rect, 0.3 if is_dimmed(slot) else (0.18 if fade.is_valid() and fade.call(slot) else 1.0))
		if dim.is_valid() and dim.call(slot):
			_draw_unavailable(rect)
		var count := count_text(slot)
		if not count.is_empty():
			UiTheme.write(_grid, style + "_count", rect.position + Vector2(3.0, 12.0), count, ItemCounts.color(items[slot].count))
	if _dragging and items.has(_held):
		var over := _slot_at(_pointer)
		if over >= 0 and over != _held:
			_grid.draw_style_box(UiTheme.style_box("drag_target"), _local_rect(over).grow(-GAP))
		_draw_item(_held, Rect2(_pointer - Vector2(cell, cell) / 2.0, Vector2(cell, cell)), 0.8)

## The round "not this one" mark in the corner of a slot `dim` rules out: fading alone read as a loading icon.
func _draw_unavailable(rect: Rect2) -> void:
	var radius := maxf(cell * 0.13, 5.0)
	var centre := rect.end - Vector2.ONE * (radius + GAP + 2.0)
	_grid.draw_circle(centre, radius + 1.5, UiTheme.ink("unavailable"), true, -1.0, true)
	_grid.draw_arc(centre, radius, 0.0, TAU, 24, UiTheme.ink("unavailable_mark"), 1.5, true)
	var across := Vector2(1.0, 1.0).normalized() * radius
	_grid.draw_line(centre - across, centre + across, UiTheme.ink("unavailable_mark"), 1.5, true)

func _draw_item(slot: int, rect: Rect2, alpha: float) -> void:
	var icon := icon_of(slot)
	var inner := rect.grow(-GAP - 1.0)
	if icon != null:
		_grid.draw_texture_rect(icon, inner, false, Color(1.0, 1.0, 1.0, alpha))
	else:
		_grid.draw_rect(inner.grow(-6.0), Color(UiTheme.MISSING, alpha))
