extends Control
## The Implants tab: the eight implant slots laid out like a body, with the load carried and the charge left under
## them. It only shows what the server sent; Dr. Lask does the fitting.

const UiTheme := preload("res://scripts/ui/ui_theme.gd")
const ItemIcons := preload("res://scripts/ui/item_icons.gd")
const GAP := 2.0
## Implant slot (its place in the server's order) -> column and row.
const PLACES := [Vector2i(1, 0), Vector2i(2, 0), Vector2i(0, 1), Vector2i(0, 2), Vector2i(2, 2), Vector2i(1, 1),
	Vector2i(2, 1), Vector2i(1, 2)]
## Height of the two lines under the slots.
const LINES := 40.0

## A right click on a fitted implant.
signal menu_requested(slot: int, at: Vector2)

## A loaded `ContentLibrary`.
var library: RefCounted
var items := {}  # implant slot -> item content id
var charge := 100
var constitution := 10

## Side of a slot with its gap.
var _cell: float

func _init(cell := 48.0) -> void:
	_cell = cell
	mouse_filter = Control.MOUSE_FILTER_PASS
	custom_minimum_size = Vector2(3.0 * _cell, 3.0 * _cell + LINES)

## `list` is every fitted implant, as the server sent it.
func show_items(list: Array) -> void:
	items = {}
	for entry: Dictionary in list:
		items[entry.slot] = entry.item
	queue_redraw()

func show_charge(percent: int) -> void:
	charge = percent
	queue_redraw()

func show_constitution(level: int) -> void:
	constitution = level
	queue_redraw()

func info(slot: int) -> Dictionary:
	var def: Dictionary = library.item(items[slot]) if library != null else {}
	if def.is_empty():
		return {"key": "", "name": "Unknown implant", "examine": "No telling what this was.", "load": 0}
	return def

func load_text() -> String:
	var carried := 0
	for slot: int in items:
		carried += int(info(slot).load)
	var limit: int = library.implant_capacity(constitution) if library != null else 0
	return "Load %d / %d" % [carried, limit]

## The fitted implant under a screen point, or -1.
func slot_under(point: Vector2) -> int:
	if not (is_visible_in_tree() and get_global_rect().has_point(point)):
		return -1
	var slot := _slot_at(point - global_position)
	return slot if items.has(slot) else -1

func slot_rect(slot: int) -> Rect2:
	var rect := _local_rect(slot)
	return Rect2(global_position + rect.position, rect.size)

func _local_rect(slot: int) -> Rect2:
	var left := floorf(maxf(size.x - 3.0 * _cell, 0.0) / 2.0)
	return Rect2(Vector2(left, 0.0) + Vector2(PLACES[slot]) * _cell, Vector2(_cell, _cell))

func _slot_at(point: Vector2) -> int:
	for slot in PLACES.size():
		if _local_rect(slot).has_point(point):
			return slot
	return -1

func _gui_input(event: InputEvent) -> void:
	if not (event is InputEventMouseButton and event.button_index in [MOUSE_BUTTON_LEFT, MOUSE_BUTTON_RIGHT]):
		return
	accept_event()
	var slot := _slot_at(event.position)
	if event.pressed and items.has(slot):
		menu_requested.emit(slot, global_position + event.position)

func _draw() -> void:
	var font := get_theme_default_font()
	var names: PackedStringArray = library.implant_slots() if library != null else PackedStringArray()
	for slot in PLACES.size():
		var rect := _local_rect(slot).grow(-GAP)
		draw_rect(rect, Color(0.0, 0.0, 0.0, 0.28))
		var edge := Color(UiTheme.CHARGE, 0.8) if items.has(slot) else Color(1.0, 1.0, 1.0, 0.055)
		draw_rect(rect, edge, false, 1.0)
		if items.has(slot):
			var icon := ItemIcons.of(info(slot).key)
			if icon != null:
				draw_texture_rect(icon, rect.grow(-3.0), false)
			else:
				draw_rect(rect.grow(-10.0), Color(1.0, 0.0, 1.0))
		elif slot < names.size():
			draw_string(font, Vector2(rect.position.x, rect.get_center().y + 3.0), names[slot],
				HORIZONTAL_ALIGNMENT_CENTER, rect.size.x, 8, Color(UiTheme.DIM, 0.75))
	var under := 3.0 * _cell + 16.0
	draw_string(font, Vector2(0.0, under), load_text(), HORIZONTAL_ALIGNMENT_CENTER, size.x, UiTheme.FONT_SMALL,
		UiTheme.TEXT)
	draw_string(font, Vector2(0.0, under + 18.0), "Charge %d%%" % charge, HORIZONTAL_ALIGNMENT_CENTER, size.x,
		UiTheme.FONT_SMALL, UiTheme.CHARGE)
