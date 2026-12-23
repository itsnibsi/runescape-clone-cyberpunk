extends Control
## Named slots placed by a picture, such as what is worn laid out like a body. It shows what the server sent and
## reports what was clicked.

const UiTheme := preload("res://scripts/ui/ui_theme.gd")
const ItemCounts := preload("res://scripts/item_counts.gd")
const ItemIcons := preload("res://scripts/ui/item_icons.gd")
const GAP := 2.0
## The worn gear: a row per list, each place the slot's index in the server's order, or -1 for a gap.
const BODY: Array = [[-1, 0, 11], [7, 8, 10], [5, 1, 6], [-1, 2, -1], [3, 4, 9]]

## A left click on an item.
signal clicked(slot: int)
## A right click on one.
signal menu_requested(slot: int, at: Vector2)

## A loaded `ContentLibrary`.
var library: RefCounted
var items := {}  # slot -> {item, count}
## Takes no clicks, while the bank has its own copy open.
var locked := false
## Side of a slot with its gap.
var cell: float
## The theme style of a slot's box; `<style>_filled` is the box of one that holds something, and its
## count and name are written in `<style>_count` and `<style>_name`.
var style := "gear_slot"

## What the library calls the slots' names by, and whether each is kept on one line.
var names_of := "gear_slots"
var one_line := false

var _at := {}  # slot -> Vector2i(column, row)
var _across: int

## `places` is shaped like `BODY`: rows of one length.
func _init(slot_side := 48.0, places: Array = BODY) -> void:
	cell = slot_side
	_across = places[0].size()
	for row in places.size():
		for column in _across:
			var slot: int = places[row][column]
			if slot >= 0:
				_at[slot] = Vector2i(column, row)
	custom_minimum_size = Vector2(_across, places.size()) * cell
	size_flags_horizontal = Control.SIZE_EXPAND_FILL
	mouse_filter = Control.MOUSE_FILTER_PASS

## `list` is every filled slot, as the server sent it.
func show_items(list: Array) -> void:
	items = {}
	for entry: Dictionary in list:
		items[entry.slot] = {"item": entry.item, "count": entry.count}
	queue_redraw()

## The item's definition, or a stand-in for one the content no longer has.
func info(slot: int) -> Dictionary:
	var def: Dictionary = library.item(items[slot].item) if library != null else {}
	if def.is_empty():
		return {"key": "", "name": "Unknown item", "examine": "No telling what this was.", "model": "", "actions": []}
	return def

## Where a slot is on screen.
func slot_rect(slot: int) -> Rect2:
	var rect := _local_rect(slot)
	return Rect2(global_position + rect.position, rect.size)

## The slot at a screen point, or -1.
func slot_under(point: Vector2) -> int:
	if not (is_visible_in_tree() and get_global_rect().has_point(point)):
		return -1
	var up := get_parent_control()
	while up != null:  # scrolled out of sight is not there
		if up is ScrollContainer and not up.get_global_rect().has_point(point):
			return -1
		up = up.get_parent_control()
	return _slot_at(point - global_position)

## Always false here; the bank asks the same of all its panels.
func dragging() -> bool:
	return false

## Draw again, after what the slots show has changed.
func refresh() -> void:
	queue_redraw()

func _local_rect(slot: int) -> Rect2:
	var left := floorf(maxf(size.x - _across * cell, 0.0) / 2.0)
	return Rect2(Vector2(left, 0.0) + Vector2(_at[slot]) * cell, Vector2(cell, cell))

func _slot_at(point: Vector2) -> int:
	for slot: int in _at:
		if _local_rect(slot).has_point(point):
			return slot
	return -1

func _gui_input(event: InputEvent) -> void:
	if not (event is InputEventMouseButton and event.button_index in [MOUSE_BUTTON_LEFT, MOUSE_BUTTON_RIGHT]):
		return
	accept_event()
	if locked:
		return
	var slot := _slot_at(event.position)
	if not (event.pressed and items.has(slot)):
		return
	if event.button_index == MOUSE_BUTTON_LEFT:
		clicked.emit(slot)
	else:
		menu_requested.emit(slot, global_position + event.position)

func _draw() -> void:
	var names: PackedStringArray = library.call(names_of) if library != null else PackedStringArray()
	for slot: int in _at:
		var rect := _local_rect(slot).grow(-GAP)
		draw_style_box(UiTheme.style_box(style + "_filled" if items.has(slot) else style), rect)
		if items.has(slot):
			var icon := ItemIcons.of(info(slot).key)
			if icon != null:
				draw_texture_rect(icon, rect.grow(-3.0), false)
			else:
				draw_rect(rect.grow(-10.0), UiTheme.MISSING)
			var held: int = items[slot].count
			if held > 1:
				UiTheme.write(self, style + "_count", rect.position + Vector2(3.0, 11.0), ItemCounts.short(held), ItemCounts.color(held))
		elif slot < names.size():
			var lines := PackedStringArray([names[slot]]) if one_line else names[slot].split(" ")
			var top := rect.get_center().y - (lines.size() - 1) * 5.0 + 3.0
			for i in lines.size():
				UiTheme.write(self, style + "_name", Vector2(rect.position.x, top + i * 10.0), lines[i], null, rect.size.x)
