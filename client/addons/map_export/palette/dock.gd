@tool
extends VBoxContainer
## The palette dock: which tool is active and what it places.

enum Mode { OFF, PLACE, WALL, GROUND }

signal changed

const Catalogue := preload("res://addons/map_export/catalogue.gd")
const Surfaces := preload("res://scripts/surfaces.gd")
const ALL_CATEGORIES := "all categories"

var _mode: OptionButton
var _search: LineEdit
var _category: OptionButton
var _list: ItemList
var _surface: OptionButton
var _hint: Label

func _ready() -> void:
	name = "Map palette"
	custom_minimum_size = Vector2(180, 260)
	_mode = OptionButton.new()
	for label in ["Off (select as usual)", "Place", "Wall line", "Ground"]:
		_mode.add_item(label)
	_mode.item_selected.connect(func(_index: int) -> void: _refresh())
	add_child(_mode)
	_hint = Label.new()
	_hint.autowrap_mode = TextServer.AUTOWRAP_WORD_SMART
	add_child(_hint)
	_search = LineEdit.new()
	_search.placeholder_text = "Search pieces"
	_search.text_changed.connect(func(_text: String) -> void: _refresh())
	add_child(_search)
	_category = OptionButton.new()
	_category.item_selected.connect(func(_index: int) -> void: _refresh())
	add_child(_category)
	_list = ItemList.new()
	_list.size_flags_vertical = Control.SIZE_EXPAND_FILL
	_list.item_selected.connect(func(_index: int) -> void: changed.emit())
	add_child(_list)
	_surface = OptionButton.new()
	for surface: String in Surfaces.ALL:
		_surface.add_item(surface)
	_surface.item_selected.connect(func(_index: int) -> void: changed.emit())
	add_child(_surface)
	var reload := Button.new()
	reload.text = "Reload catalogue"
	reload.pressed.connect(func() -> void:
		Catalogue.reload()
		_fill_categories()
		_refresh())
	add_child(reload)
	_fill_categories()
	_refresh()

func mode() -> Mode:
	return _mode.selected as Mode

func turn_off() -> void:
	_mode.select(Mode.OFF)
	_refresh()

## The chosen object key, or "" if none fits the current tool.
func selected_key() -> String:
	var picked := _list.get_selected_items()
	return "" if picked.is_empty() else _list.get_item_metadata(picked[0])

func selected_surface() -> String:
	return _surface.get_item_text(_surface.selected)

func _fill_categories() -> void:
	var categories := {}
	var library := Catalogue.library()
	for key: String in library.object_keys():
		categories[library.object(key).category] = true
	var names := categories.keys()
	names.sort()
	_category.clear()
	_category.add_item(ALL_CATEGORIES)
	for category: String in names:
		_category.add_item(category)

func _refresh() -> void:
	var pieces := mode() == Mode.PLACE or mode() == Mode.WALL
	for control: Control in [_search, _category, _list]:
		control.visible = pieces
	_surface.visible = mode() == Mode.GROUND
	_hint.text = ["", "Click to place. R turns.", "Drag along tile edges.", "Drag a rectangle."][mode()]

	var kept := selected_key()
	_list.clear()
	var library := Catalogue.library()
	var wanted := _search.text.strip_edges().to_lower()
	var category := _category.get_item_text(_category.selected)
	for key: String in library.object_keys():
		var def: Dictionary = library.object(key)
		if mode() == Mode.WALL and not def.wall:
			continue
		if category != ALL_CATEGORIES and def.category != category:
			continue
		var label: String = def.name if not def.name.is_empty() else key.get_slice(".", 1)
		if not wanted.is_empty() and not (label.to_lower().contains(wanted) or key.contains(wanted)):
			continue
		var index := _list.add_item(label)
		_list.set_item_metadata(index, key)
		_list.set_item_tooltip(index, "%s (%dx%d)" % [key, def.width, def.length])
		if key == kept:
			_list.select(index)
	changed.emit()
