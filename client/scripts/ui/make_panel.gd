extends "res://scripts/ui/built_window.gd"
## What a station can make, over the middle of the screen, made from `content/ui/make.toml`: a line for each thing
## with what it takes. A left click makes the chosen amount, one at a time; right click offers the others. A line is
## dimmed until it can be made. What is far above the player's level stays behind "Show all", so the window is no
## bigger than what matters now. The server decides what happens; this asks through `conn`. What the file cannot
## say is here: the lines, what each takes, and how tall the window stands.

const ItemIcons := preload("res://scripts/ui/item_icons.gd")
const ICON := 28.0
const LINE := ICON + 8.0
## Lines seen at once, the rest scroll; and how many of the next levels' things are shown before "Show all".
const LINES := 6
const NEXT := 2
## What is left of the screen above and below a long list, for the title, the amounts and a margin.
const AROUND := 200.0
const DIMMED := Color(1.0, 1.0, 1.0, 0.45)

## The lines, and the scroll round them; kept up to date when the window is made again.
var _list: Control
var _scroll: ScrollContainer
## How many a left click makes.
var picks: AmountRow:
	get:
		return parts.picks
var close_button: Button:
	get:
		return parts.shut
var title_label: Label:
	get:
		return parts.heading

var _station := -1
var _all_shown := false
var _lines := {}  # name -> {button, note label, recipe}
var _levels := {}  # skill name -> level
var _held := {}  # item id -> how many are carried

func _init(library: RefCounted) -> void:
	super("make", library)
	needs = {"frame": "panel", "heading": "label", "shut": "button", "body": "scroll",
		"lines": "list", "more": "button", "picks": "amount"}
	visible = false
	acted.connect(func(action: String) -> void:
		if action == "more":
			_all_shown = not _all_shown
			_refresh())
	rebuilt.connect(_wire)
	_wire()

func _ready() -> void:
	get_viewport().size_changed.connect(_fit)

## What the new controls need from here: the lines again, as they were.
func _wire() -> void:
	_list = parts.lines
	_scroll = parts.body
	if _station >= 0:
		var was := visible
		var all := _all_shown
		_show_station(_station, false)
		_all_shown = all
		visible = was
		_refresh()

## As tall as its lines, up to `LINES` of them or what the screen allows: the rest scrolls.
func _fit() -> void:
	if not visible or not is_inside_tree():
		return
	var most := (LINE + UiTheme.TIGHT) * LINES - UiTheme.TIGHT
	var room := clampf(get_viewport_rect().size.y - AROUND, LINE, most)
	_scroll.custom_minimum_size.y = minf(_list.get_combined_minimum_size().y, room)
	reset_size()

## The server says the station with content id `station` is open.
func open(station: int) -> void:
	_show_station(station, true)

func _show_station(station: int, ready_first: bool) -> void:
	_station = station
	for child: Node in _list.get_children():
		_list.remove_child(child)
		child.queue_free()
	_lines.clear()
	var rows := []
	var recipes: Array = _library.recipes(station) if _library != null else []
	for recipe: Dictionary in recipes:
		tell("make.title", recipe.station_name)
		rows.append(_row(recipe))
	fill_list("make.lines", rows)
	picks.stop_typing()
	visible = true
	_all_shown = false
	_scroll.scroll_vertical = 0
	_refresh()
	if ready_first:
		# What can be made now comes first. Only on opening: lines do not jump about while things are made.
		var ready := _lines.keys().filter(func(name: String) -> bool: return not is_dimmed(name))
		for i in ready.size():
			_list.move_child(_lines[ready[i]].button, i)

func show_carried(items: Array) -> void:
	_held.clear()
	for item: Dictionary in items:
		_held[item.item] = _held.get(item.item, 0) + item.count
	_refresh()

func show_levels(levels: Dictionary) -> void:
	_levels = levels
	_refresh()

func title() -> String:
	return parts.heading.text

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
	return parts.more

## The right-click menu of a line.
func line_entries(name: String) -> Array:
	var recipe: Dictionary = _lines[name].recipe
	var made: Dictionary = _library.item(recipe.output)
	var target := {"kind": "item", "name": made.name, "examine": made.examine, "level": 0}
	return picks.entries("Make", target, _craft.bind(recipe.id))

func _row(recipe: Dictionary) -> Button:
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
	button.pressed.connect(func() -> void: _craft(picks.amount, recipe.id))
	button.gui_input.connect(func(event: InputEvent) -> void:
		if event is InputEventMouseButton and event.pressed and event.button_index == MOUSE_BUTTON_RIGHT:
			button.accept_event()
			menu_requested.emit(line_entries(made.name), button.get_global_mouse_position()))
	_lines[made.name] = {"button": button, "note": note, "recipe": recipe}
	return button

func _craft(amount: int, recipe: int) -> void:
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
	parts.more.visible = not hidden.is_empty()
	parts.more.text = "Show fewer" if _all_shown else "Show %d more, at higher levels" % hidden.size()
	_fit()
