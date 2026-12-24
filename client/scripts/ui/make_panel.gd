extends PanelContainer
## What a station can make, over the middle of the screen: a line for each thing with what it takes. A left click makes
## the chosen amount, one at a time; right click offers the others. A line is dimmed until it can be made. What is far
## above the player's level stays behind "Show all", so the window is no bigger than what matters now. The server
## decides what happens; this asks through `conn`.

const UiTheme := preload("res://scripts/ui/ui_theme.gd")
const CloseButton := preload("res://scripts/ui/close_button.gd")
const AmountRow := preload("res://scripts/ui/amount_row.gd")
const ItemIcons := preload("res://scripts/ui/item_icons.gd")
const ICON := 28.0
const LINE := ICON + 8.0
const WIDTH := 330.0
## Lines seen at once, the rest scroll; and how many of the next levels' things are shown before "Show all".
const LINES := 6
const NEXT := 2
## What is left of the screen above and below a long list, for the title, the amounts and a margin.
const AROUND := 200.0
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
var _more := Button.new()  # shows what is still far off, or hides it again
var _all_shown := false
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
	_more.flat = true
	_more.focus_mode = Control.FOCUS_NONE
	_more.add_theme_color_override(&"font_color", UiTheme.DIM)
	_more.pressed.connect(func() -> void:
		_all_shown = not _all_shown
		_refresh())
	all.add_child(_more)
	all.add_child(HSeparator.new())
	all.add_child(picks)
	close_button.pressed.connect(dismiss)

func _ready() -> void:
	get_viewport().size_changed.connect(_fit)

## As tall as its lines, up to `LINES` of them or what the screen allows: the rest scrolls.
func _fit() -> void:
	if not visible or not is_inside_tree():
		return
	var most := (LINE + UiTheme.TIGHT) * LINES - UiTheme.TIGHT
	var room := clampf(get_viewport_rect().size.y - AROUND, LINE, most)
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
	_all_shown = false
	_scroll.scroll_vertical = 0
	_refresh()
	# What can be made now comes first. Only on opening: lines do not jump about while things are made.
	var ready := _lines.keys().filter(func(name: String) -> bool: return not is_dimmed(name))
	for i in ready.size():
		_list.move_child(_lines[ready[i]].button, i)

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

## Whether a line is on the list now, or behind "Show all".
func is_listed(name: String) -> bool:
	return _lines[name].button.visible

## The button that shows the rest, for tests.
func more_button() -> Button:
	return _more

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
	button.custom_minimum_size.y = LINE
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
	_show_near()

## List what the player has the level for and the next `NEXT` things after it; the rest is behind the button.
func _show_near() -> void:
	var later: Array = _lines.keys().filter(func(name: String) -> bool:
		return _levels.get(_lines[name].recipe.skill, 1) < _lines[name].recipe.level)
	later.sort_custom(func(a: String, b: String) -> bool: return _lines[a].recipe.level < _lines[b].recipe.level)
	var hidden := later.slice(NEXT)
	for name: String in _lines:
		_lines[name].button.visible = _all_shown or name not in hidden
	_more.visible = not hidden.is_empty()
	_more.text = "Show fewer" if _all_shown else "Show %d more, at higher levels" % hidden.size()
	_fit()
