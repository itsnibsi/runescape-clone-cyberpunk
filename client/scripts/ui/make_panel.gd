extends PanelContainer
## What a station can make, over the middle of the screen: a line for each thing with what it takes. A left click makes
## the chosen amount, one at a time; right click offers the others. A line is dimmed until it can be made. The server
## decides what happens; this asks through `conn`.

const UiTheme := preload("res://scripts/ui/ui_theme.gd")
const CloseButton := preload("res://scripts/ui/close_button.gd")
const AmountRow := preload("res://scripts/ui/amount_row.gd")
const ItemIcons := preload("res://scripts/ui/item_icons.gd")
const ICON := 32.0
const WIDTH := 380.0
## What is left of the screen above and below a long list, for the title, the amounts and a margin.
const AROUND := 160.0
const DIMMED := Color(1.0, 1.0, 1.0, 0.45)

signal menu_requested(entries: Array, at: Vector2)
## Something to carry out: making.
signal chosen(entry: Dictionary)

## The `GameConnection`.
var conn: Node

var close_button := CloseButton.new()
var title_label := Label.new()
var picks := AmountRow.new("Make")

var _library: RefCounted
var _list := VBoxContainer.new()
var _scroll := ScrollContainer.new()
var _lines := {}  # name -> {button, note label, recipe}
var _levels := {}  # skill name -> level
var _held := {}  # item id -> how many are carried

func _init(library: RefCounted) -> void:
	_library = library
	theme = UiTheme.theme()
	theme_type_variation = &"BoardPanel"
	visible = false
	var all := VBoxContainer.new()
	all.custom_minimum_size.x = WIDTH
	all.add_theme_constant_override(&"separation", UiTheme.GAP)
	add_child(all)
	all.add_child(UiTheme.header(title_label, close_button))
	_list.add_theme_constant_override(&"separation", UiTheme.TIGHT)
	_list.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	_scroll.horizontal_scroll_mode = ScrollContainer.SCROLL_MODE_DISABLED
	_scroll.add_child(_list)
	all.add_child(_scroll)
	all.add_child(HSeparator.new())
	all.add_child(picks)
	close_button.pressed.connect(dismiss)

func _ready() -> void:
	get_viewport().size_changed.connect(_fit)

## As tall as its lines, or as the screen allows: the rest scrolls.
func _fit() -> void:
	if not visible or not is_inside_tree():
		return
	var room := maxf(get_viewport_rect().size.y - AROUND, ICON + 10.0)
	_scroll.custom_minimum_size.y = minf(_list.get_combined_minimum_size().y, room)
	reset_size()

## No click or scroll on the panel reaches the world behind it.
func _gui_input(event: InputEvent) -> void:
	if event is InputEventMouseButton:
		accept_event()

## The server says the station with content id `station` is open.
func open(station: int) -> void:
	for child: Node in _list.get_children():
		_list.remove_child(child)
		child.queue_free()
	_lines.clear()
	var recipes: Array = _library.recipes(station) if _library != null else []
	for recipe: Dictionary in recipes:
		title_label.text = recipe.station_name
		_add(recipe)
	picks.stop_typing()
	visible = true
	_scroll.scroll_vertical = 0
	_refresh()
	_fit()

func close() -> void:
	picks.stop_typing()
	visible = false

## Closed by the player, so the server is told.
func dismiss() -> void:
	close()
	if conn != null:
		conn.make_close()

func show_carried(items: Array) -> void:
	_held.clear()
	for item: Dictionary in items:
		_held[item.item] = _held.get(item.item, 0) + item.count
	_refresh()

func show_levels(levels: Dictionary) -> void:
	_levels = levels
	_refresh()

func title() -> String:
	return title_label.text

func names() -> Array:
	return _lines.keys()

func line(name: String) -> Button:
	return _lines[name].button

func note_of(name: String) -> String:
	return _lines[name].note.text

func is_dimmed(name: String) -> bool:
	return _lines[name].button.modulate == DIMMED

## The right-click menu of a line.
func entries(name: String) -> Array:
	var recipe: Dictionary = _lines[name].recipe
	var made: Dictionary = _library.item(recipe.output)
	var target := {"kind": "item", "name": made.name, "examine": made.examine, "level": 0}
	return picks.entries("Make", target, _make.bind(recipe.id))

func _add(recipe: Dictionary) -> void:
	var made: Dictionary = _library.item(recipe.output)
	var button := Button.new()
	button.focus_mode = Control.FOCUS_NONE
	button.custom_minimum_size.y = ICON + 10.0
	var row := HBoxContainer.new()
	row.mouse_filter = Control.MOUSE_FILTER_IGNORE
	button.add_child(row)
	row.add_theme_constant_override(&"separation", UiTheme.GAP)
	row.set_anchors_and_offsets_preset(Control.PRESET_FULL_RECT, Control.PRESET_MODE_MINSIZE, UiTheme.TIGHT)
	row.offset_left = UiTheme.GAP
	row.offset_right = -UiTheme.GAP
	var icon := TextureRect.new()
	icon.texture = ItemIcons.of(made.key)
	icon.custom_minimum_size = Vector2(ICON, ICON)
	icon.expand_mode = TextureRect.EXPAND_IGNORE_SIZE
	icon.stretch_mode = TextureRect.STRETCH_KEEP_ASPECT_CENTERED
	var name_label := Label.new()
	name_label.text = made.name
	name_label.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	name_label.add_theme_color_override(&"font_color", UiTheme.NAME_ITEM)
	var note := Label.new()
	note.add_theme_color_override(&"font_color", UiTheme.DIM)
	for part: Control in [icon, name_label, note]:
		part.mouse_filter = Control.MOUSE_FILTER_IGNORE
		row.add_child(part)
	button.pressed.connect(func() -> void: _make(picks.amount, recipe.id))
	button.gui_input.connect(func(event: InputEvent) -> void:
		if event is InputEventMouseButton and event.pressed and event.button_index == MOUSE_BUTTON_RIGHT:
			button.accept_event()
			menu_requested.emit(entries(made.name), button.get_global_mouse_position()))
	_list.add_child(button)
	_lines[made.name] = {"button": button, "note": note, "recipe": recipe}

func _make(amount: int, recipe: int) -> void:
	chosen.emit({"kind": "panel", "run": func() -> void: conn.make(recipe, amount)})

## What each line says it takes, and whether it can be made now.
func _refresh() -> void:
	for name: String in _lines:
		var recipe: Dictionary = _lines[name].recipe
		var low: bool = _levels.get(recipe.skill, 1) < recipe.level
		var short := false
		var takes := PackedStringArray()
		for input: Dictionary in recipe.inputs:
			takes.append("%d %s" % [input.count, input.name])
			short = short or _held.get(input.item, 0) < input.count
		_lines[name].note.text = "%s %d" % [recipe.skill, recipe.level] if low else ", ".join(takes)
		_lines[name].button.modulate = DIMMED if low or short else Color.WHITE
