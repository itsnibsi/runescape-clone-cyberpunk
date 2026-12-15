@tool
extends VBoxContainer
## The palette dock: which tool is active and what it places.

enum Mode { SELECT, PLACE, WALL, GROUND, ERASE, CAPTURE, STAMP }

## The toolbar, in order. There are no shortcut keys: the buttons are the only way to switch.
const TOOLS := [
	{"mode": Mode.SELECT, "label": "Select", "tip": "Select, move and delete as usual"},
	{"mode": Mode.PLACE, "label": "Place", "tip": "Place one piece per click"},
	{"mode": Mode.WALL, "label": "Wall", "tip": "Drag a wall along tile edges"},
	{"mode": Mode.GROUND, "label": "Ground", "tip": "Drag a rectangle of ground"},
	{"mode": Mode.ERASE, "label": "Erase", "tip": "Click or drag a rectangle to remove pieces"},
	{"mode": Mode.CAPTURE, "label": "Capture", "tip": "Keep a rectangle of pieces as a template"},
	{"mode": Mode.STAMP, "label": "Stamp", "tip": "Place a saved template"},
]


signal changed

const Catalogue := preload("res://addons/map_export/catalogue.gd")
const Surfaces := preload("res://scripts/surfaces.gd")
const Templates := preload("res://addons/map_export/palette/templates.gd")
const ALL_CATEGORIES := "all categories"

var _mode: Mode = Mode.SELECT
var _buttons: Array[Button] = []
var _search: LineEdit
var _category: OptionButton
var _list: ItemList
var _surface: OptionButton
var _hint: Label
var _template_name: LineEdit
var _templates: ItemList
var _saved: Array = []

func _ready() -> void:
	name = "Map palette"
	custom_minimum_size = Vector2(180, 260)
	var bar := HFlowContainer.new()
	var group := ButtonGroup.new()
	for tool: Dictionary in TOOLS:
		var button := Button.new()
		button.text = tool.label
		button.toggle_mode = true
		button.button_group = group
		button.tooltip_text = tool.tip
		button.pressed.connect(set_mode.bind(tool.mode))
		bar.add_child(button)
		_buttons.append(button)
	add_child(bar)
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
	_template_name = LineEdit.new()
	_template_name.placeholder_text = "Template name"
	add_child(_template_name)
	_templates = ItemList.new()
	_templates.size_flags_vertical = Control.SIZE_EXPAND_FILL
	_templates.item_selected.connect(func(_index: int) -> void: changed.emit())
	add_child(_templates)
	var edits := HFlowContainer.new()
	var rename := Button.new()
	rename.text = "Rename"
	rename.tooltip_text = "Give the chosen template the name typed above"
	rename.pressed.connect(func() -> void:
		if not Templates.rename(selected_template().get("name", ""), capture_name()):
			push_warning("Not renamed: pick a template and type a new, unused name.")
		reload_templates())
	edits.add_child(rename)
	var remove := Button.new()
	remove.text = "Delete"
	remove.tooltip_text = "Delete the chosen template's file"
	remove.pressed.connect(func() -> void:
		Templates.remove(selected_template().get("name", ""))
		reload_templates())
	edits.add_child(remove)
	add_child(edits)
	var reload := Button.new()
	reload.text = "Reload catalogue"
	reload.pressed.connect(func() -> void:
		Catalogue.reload()
		reload_templates()
		_fill_categories()
		_refresh())
	add_child(reload)
	_fill_categories()
	set_mode(Mode.SELECT)

## What to call a captured arrangement.
func capture_name() -> String:
	return _template_name.text.strip_edges()

## The chosen template, or empty.
func selected_template() -> Dictionary:
	var picked := _templates.get_selected_items()
	return {} if picked.is_empty() else _saved[picked[0]]

## Read the saved templates again, keeping the choice by name.
func reload_templates() -> void:
	var kept: String = selected_template().get("name", "")
	_saved = Templates.load_all()
	_templates.clear()
	for template: Dictionary in _saved:
		var index := _templates.add_item("%s (%d)" % [template.name, template.objects.size()])
		if template.name == kept:
			_templates.select(index)
	changed.emit()

func mode() -> Mode:
	return _mode

func set_mode(mode: Mode) -> void:
	_mode = mode
	_buttons[mode].set_pressed_no_signal(true)
	_refresh()

func turn_off() -> void:
	set_mode(Mode.SELECT)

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
	_template_name.visible = mode() == Mode.CAPTURE
	_templates.visible = mode() == Mode.STAMP
	_hint.text = ["", "Click to place. R turns.", "Drag along tile edges.", "Drag a rectangle.",
		"Click a piece, or drag a rectangle round several.",
		"Name it, then drag a rectangle round the objects to keep.", "Click to place the chosen template. R turns."][mode()]
	if mode() == Mode.STAMP and _saved.is_empty():
		reload_templates()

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
