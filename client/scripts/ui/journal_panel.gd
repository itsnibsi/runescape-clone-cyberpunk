extends "res://scripts/ui/built_window.gd"
## The Journal window (`content/ui/journal.toml`), and the left of the quest book: every quest by name, coloured by where it stands, with the next step under those under way.
## A row of filters, a sort and a search sit above it; a pin on each row puts the quest on the tracker. Pressing a quest
## opens it in the quest book.

## Not started, under way, finished.
static var COLORS: Dictionary:
	get:
		return {"new": UiTheme.ink("quest_new"), "active": UiTheme.ink("quest_active"), "done": UiTheme.ink("quest_done")}
const ABOUT := {"new": "Not started", "active": "Under way", "done": "Finished"}
## In the order of `journal.filter`.
const FILTERS := ["all", "new", "active", "done"]

## A quest was pressed.
signal picked(quest: String)
## The pin on a quest was pressed.
signal pin_toggled(quest: String)

var filter := "all"
var by_name := false  # sorted by name rather than by where each stands
var search := ""

var _entries: Array = []
var _pins: Array = []
var _buttons := {}  # quest name -> Button
var _pin_buttons := {}  # quest name -> Button
var _shown: Array = []  # names listed now, in order

func _init() -> void:
	super("journal", null)
	needs = {"filter": "dropdown", "order": "cycle", "search": "field", "quests": "list"}
	rebuilt.connect(_listen)
	_listen()

func _listen() -> void:
	parts.filter.chosen.connect(func(index: int) -> void: set_filter(FILTERS[index]))
	parts.order.chosen.connect(func(index: int) -> void: set_by_name(index == 1))
	parts.search.text_changed.connect(set_search)
	_rebuild()

## `entries` as `quest_guide.journal()` gives them.
func show_quests(entries: Array) -> void:
	if entries == _entries:
		return
	_entries = entries
	_rebuild()

## The names pinned to the tracker, in order.
func set_pins(pins: Array) -> void:
	if pins == _pins:
		return
	_pins = pins.duplicate()
	for name: String in _pin_buttons:
		_mark_pin(name)

func set_filter(which: String) -> void:
	filter = which
	parts.filter.show_pick(FILTERS.find(which))
	_rebuild()

func set_by_name(on: bool) -> void:
	by_name = on
	parts.order.show_pick(1 if on else 0)
	_rebuild()

func set_search(text: String) -> void:
	search = text.strip_edges()
	_rebuild()

func _visible_entries() -> Array:
	var out := _entries.filter(func(e: Dictionary) -> bool:
		return (filter == "all" or e.state == filter) and (search.is_empty() or search.to_lower() in e.name.to_lower()))
	if by_name:
		out.sort_custom(func(a: Dictionary, b: Dictionary) -> bool: return a.name.naturalnocasecmp_to(b.name) < 0)
	return out

func _rebuild() -> void:
	_buttons.clear()
	_pin_buttons.clear()
	_shown = []
	var shown := _visible_entries()
	var rows := []
	if shown.is_empty():
		var note := Label.new()
		note.text = "No quests match." if not _entries.is_empty() else "No quests yet."
		note.theme_type_variation = &"Note"
		rows.append(note)
	for entry: Dictionary in shown:
		_shown.append(entry.name)
		rows.append(_row(entry))
	fill_list("journal.quests", rows)

func _row(entry: Dictionary) -> Control:
	var row := HBoxContainer.new()
	row.add_theme_constant_override("separation", UiTheme.TIGHT)
	var pin := Button.new()
	pin.toggle_mode = true
	pin.focus_mode = Control.FOCUS_NONE
	pin.mouse_default_cursor_shape = Control.CURSOR_POINTING_HAND
	pin.size_flags_vertical = Control.SIZE_SHRINK_BEGIN
	pin.pressed.connect(func() -> void: pin_toggled.emit(entry.name))
	# Nothing to track once a quest is finished.
	pin.visible = entry.state != "done"
	row.add_child(pin)
	_pin_buttons[entry.name] = pin
	_mark_pin(entry.name)
	var stack := VBoxContainer.new()
	stack.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	stack.add_theme_constant_override("separation", 0)
	var button := quest_button_for(entry.name, entry.state)
	button.pressed.connect(func() -> void: picked.emit(entry.name))
	stack.add_child(button)
	if entry.state == "active":
		var next := Label.new()
		next.text = entry.text
		next.theme_type_variation = &"Note"
		next.autowrap_mode = TextServer.AUTOWRAP_WORD_SMART
		next.mouse_filter = Control.MOUSE_FILTER_IGNORE
		stack.add_child(next)
	row.add_child(stack)
	_buttons[entry.name] = button
	return row

static func quest_button_for(quest: String, state: String) -> Button:
	var button := Button.new()
	button.text = quest
	button.alignment = HORIZONTAL_ALIGNMENT_LEFT
	button.text_overrun_behavior = TextServer.OVERRUN_TRIM_ELLIPSIS
	button.focus_mode = Control.FOCUS_NONE
	button.mouse_default_cursor_shape = Control.CURSOR_POINTING_HAND
	button.tooltip_text = "%s\n%s" % [quest, ABOUT[state]]
	for style: StringName in [&"font_color", &"font_hover_color", &"font_pressed_color"]:
		button.add_theme_color_override(style, COLORS[state])
	return button

func _mark_pin(name: String) -> void:
	var on := _pins.has(name)
	var pin: Button = _pin_buttons[name]
	pin.set_pressed_no_signal(on)
	pin.text = "*" if on else "+"
	pin.tooltip_text = "Pinned to the tracker. Press to unpin." if on else "Press to pin to the tracker."

## What the window knows, a line a quest; for tests. Only what the filters let through.
func lines() -> PackedStringArray:
	var out := PackedStringArray()
	for entry: Dictionary in _visible_entries():
		out.append("%s: %s" % [entry.name, entry.text])
	return out

func quest_button(quest: String) -> Button:
	return _buttons.get(quest)

func pin_button(quest: String) -> Button:
	return _pin_buttons.get(quest)

## The names listed now, in order.
func shown() -> Array:
	return _shown
