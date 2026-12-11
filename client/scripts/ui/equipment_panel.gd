extends VBoxContainer
## What is worn, laid out roughly like a body, and a tab for implants. It shows what the server sent and reports
## what was clicked.

const UiTheme := preload("res://scripts/ui/ui_theme.gd")
const ItemCounts := preload("res://scripts/item_counts.gd")
const ItemIcons := preload("res://scripts/ui/item_icons.gd")
const ImplantsPage := preload("res://scripts/ui/implants_page.gd")
const GAP := 2.0
## Gear slot (its place in the server's order) -> column and row.
const PLACES := [Vector2i(1, 0), Vector2i(1, 2), Vector2i(1, 3), Vector2i(0, 4), Vector2i(1, 4), Vector2i(0, 2),
	Vector2i(2, 2), Vector2i(0, 1), Vector2i(1, 1), Vector2i(2, 4), Vector2i(2, 1), Vector2i(2, 0)]

## A left click on a worn item.
signal clicked(slot: int)
## A right click on one.
signal menu_requested(slot: int, at: Vector2)

## A loaded `ContentLibrary`.
var library: RefCounted:
	set(value):
		library = value
		implants.library = value
## The Implants tab.
var implants: ImplantsPage
var items := {}  # gear slot -> {item, count}

var _tabs: Array[Button] = []
var _pages: Array[Control] = []
var _grid := Control.new()
## Side of a slot with its gap.
var _cell: float

## Takes no clicks, while the bank has its own copy open.
var locked := false

func _init(cell := 48.0, tabbed := true) -> void:
	_cell = cell
	implants = ImplantsPage.new(cell)
	mouse_filter = Control.MOUSE_FILTER_PASS
	var row := HBoxContainer.new()
	row.alignment = BoxContainer.ALIGNMENT_CENTER
	row.visible = tabbed
	add_child(row)
	var scroll := ScrollContainer.new()
	scroll.horizontal_scroll_mode = ScrollContainer.SCROLL_MODE_DISABLED
	scroll.mouse_filter = Control.MOUSE_FILTER_PASS
	_grid.custom_minimum_size = Vector2(3.0, 5.0) * _cell
	_grid.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	_grid.mouse_filter = Control.MOUSE_FILTER_PASS
	_grid.draw.connect(_paint)
	_grid.gui_input.connect(_on_input)
	scroll.add_child(_grid)
	var fitted := ScrollContainer.new()
	fitted.horizontal_scroll_mode = ScrollContainer.SCROLL_MODE_DISABLED
	fitted.mouse_filter = Control.MOUSE_FILTER_PASS
	implants.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	fitted.add_child(implants)
	_pages = [scroll, fitted]
	for page: Control in _pages:
		page.size_flags_vertical = Control.SIZE_EXPAND_FILL
		add_child(page)
	for title: String in ["Gear", "Implants"]:
		var tab := Button.new()
		tab.text = title
		tab.toggle_mode = true
		tab.focus_mode = Control.FOCUS_NONE
		tab.pressed.connect(show_tab.bind(_tabs.size()))
		row.add_child(tab)
		_tabs.append(tab)
	show_tab(0)

## Always false here; the bank asks the same of all its panels.
func dragging() -> bool:
	return false

func show_tab(index: int) -> void:
	for i in _pages.size():
		_pages[i].visible = i == index
		_tabs[i].set_pressed_no_signal(i == index)

## `list` is every filled gear slot, as the server sent it.
func show_items(list: Array) -> void:
	items = {}
	for entry: Dictionary in list:
		items[entry.slot] = {"item": entry.item, "count": entry.count}
	_grid.queue_redraw()

## The item's definition, or a stand-in for one the content no longer has.
func info(slot: int) -> Dictionary:
	var def: Dictionary = library.item(items[slot].item) if library != null else {}
	if def.is_empty():
		return {"key": "", "name": "Unknown item", "examine": "No telling what this was."}
	return def

## Where a gear slot is on screen.
func slot_rect(slot: int) -> Rect2:
	var rect := _local_rect(slot)
	return Rect2(_grid.global_position + rect.position, rect.size)

## The gear slot at a screen point, or -1.
func slot_under(point: Vector2) -> int:
	if not (_grid.is_visible_in_tree() and _pages[0].get_global_rect().has_point(point)):
		return -1
	return _slot_at(point - _grid.global_position)

func _local_rect(slot: int) -> Rect2:
	var left := floorf(maxf(_grid.size.x - 3.0 * _cell, 0.0) / 2.0)
	return Rect2(Vector2(left, 0.0) + Vector2(PLACES[slot]) * _cell, Vector2(_cell, _cell))

func _slot_at(point: Vector2) -> int:
	for slot in PLACES.size():
		if _local_rect(slot).has_point(point):
			return slot
	return -1

func _on_input(event: InputEvent) -> void:
	if not (event is InputEventMouseButton and event.button_index in [MOUSE_BUTTON_LEFT, MOUSE_BUTTON_RIGHT]):
		return
	_grid.accept_event()
	if locked:
		return
	var slot := _slot_at(event.position)
	if not (event.pressed and items.has(slot)):
		return
	if event.button_index == MOUSE_BUTTON_LEFT:
		clicked.emit(slot)
	else:
		menu_requested.emit(slot, _grid.global_position + event.position)

func _paint() -> void:
	var font := get_theme_default_font()
	var names: PackedStringArray = library.gear_slots() if library != null else PackedStringArray()
	for slot in PLACES.size():
		var rect := _local_rect(slot).grow(-GAP)
		_grid.draw_rect(rect, Color(0.0, 0.0, 0.0, 0.28))
		_grid.draw_rect(rect, Color(1.0, 1.0, 1.0, 0.055), false, 1.0)
		if items.has(slot):
			var icon := ItemIcons.of(info(slot).key)
			if icon != null:
				_grid.draw_texture_rect(icon, rect.grow(-3.0), false)
			else:
				_grid.draw_rect(rect.grow(-10.0), Color(1.0, 0.0, 1.0))
			var held: int = items[slot].count
			if held > 1:
				_grid.draw_string(font, rect.position + Vector2(3.0, 11.0), ItemCounts.short(held),
					HORIZONTAL_ALIGNMENT_LEFT, -1, UiTheme.FONT_SMALL, ItemCounts.color(held))
		elif slot < names.size():
			var lines := names[slot].split(" ")
			var top := rect.get_center().y - (lines.size() - 1) * 5.0 + 3.0
			for i in lines.size():
				_grid.draw_string(font, Vector2(rect.position.x, top + i * 10.0), lines[i],
					HORIZONTAL_ALIGNMENT_CENTER, rect.size.x, 9, Color(UiTheme.DIM, 0.75))
