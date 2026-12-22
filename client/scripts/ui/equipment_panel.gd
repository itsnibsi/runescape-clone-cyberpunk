extends VBoxContainer
## What is worn, laid out roughly like a body, and a tab for implants. It shows what the server sent and reports
## what was clicked.

const WornGrid := preload("res://scripts/ui/worn_grid.gd")
const ImplantsPage := preload("res://scripts/ui/implants_page.gd")

## A left click on a worn item.
signal clicked(slot: int)
## A right click on one.
signal menu_requested(slot: int, at: Vector2)

## A loaded `ContentLibrary`.
var library: RefCounted:
	set(value):
		library = value
		_grid.library = value
		implants.library = value
## The Implants tab.
var implants: ImplantsPage
var items: Dictionary:  # gear slot -> {item, count}
	get:
		return _grid.items

var _tabs: Array[Button] = []
var _pages: Array[Control] = []
var _grid: WornGrid

## Takes no clicks, while the bank has its own copy open.
var locked := false:
	set(value):
		locked = value
		_grid.locked = value

func _init(cell := 48.0, tabbed := true) -> void:
	_grid = WornGrid.new(cell)
	_grid.clicked.connect(clicked.emit)
	_grid.menu_requested.connect(menu_requested.emit)
	implants = ImplantsPage.new(cell)
	mouse_filter = Control.MOUSE_FILTER_PASS
	var row := HBoxContainer.new()
	row.alignment = BoxContainer.ALIGNMENT_CENTER
	row.visible = tabbed
	add_child(row)
	var scroll := ScrollContainer.new()
	scroll.horizontal_scroll_mode = ScrollContainer.SCROLL_MODE_DISABLED
	scroll.mouse_filter = Control.MOUSE_FILTER_PASS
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
	_grid.show_items(list)

## The item's definition, or a stand-in for one the content no longer has.
func info(slot: int) -> Dictionary:
	return _grid.info(slot)

## Where a gear slot is on screen.
func slot_rect(slot: int) -> Rect2:
	return _grid.slot_rect(slot)

## The gear slot at a screen point, or -1.
func slot_under(point: Vector2) -> int:
	# The scroll is what shows of the grid.
	return _grid.slot_under(point) if _pages[0].get_global_rect().has_point(point) else -1
