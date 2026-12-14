extends VBoxContainer
## The Journal window's list: every quest by name, coloured by where it stands, with the next step under those under way.
## A row of filters, a sort and a search sit above it; a pin on each row puts the quest on the tracker. Pressing a quest
## opens it in the quest book.

const UiTheme := preload("res://scripts/ui/ui_theme.gd")

## Not started, under way, finished.
const COLORS := {"new": Color(0.9, 0.38, 0.32), "active": Color(0.93, 0.76, 0.3), "done": Color(0.45, 0.8, 0.42)}
const ABOUT := {"new": "Not started", "active": "Under way", "done": "Finished"}
const FILTERS := [["all", "All"], ["new", "Not started"], ["active", "Active"], ["done", "Done"]]

## A quest was pressed.
signal picked(quest: String)
## The pin on a quest was pressed.
signal pin_toggled(quest: String)

var filter := "all"
var by_name := false  # sorted by name rather than by where each stands
var search := ""

var _list := VBoxContainer.new()
var _entries: Array = []
var _pins: Array = []
var _buttons := {}  # quest name -> Button
var _pin_buttons := {}  # quest name -> Button
var _filter_box := OptionButton.new()
var _sort_button := Button.new()
var _box := LineEdit.new()
var _shown: Array = []  # names listed now, in order

func _init() -> void:
	theme = UiTheme.theme()
	mouse_filter = Control.MOUSE_FILTER_PASS
	add_theme_constant_override("separation", UiTheme.TIGHT)
	var tools := HBoxContainer.new()
	tools.add_theme_constant_override("separation", UiTheme.TIGHT)
	_filter_box.focus_mode = Control.FOCUS_NONE
	_filter_box.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	_filter_box.tooltip_text = "Show quests by where they stand."
	for pair: Array in FILTERS:
		_filter_box.add_item(pair[1])
	_filter_box.item_selected.connect(func(index: int) -> void: set_filter(FILTERS[index][0]))
	tools.add_child(_filter_box)
	_sort_button.focus_mode = Control.FOCUS_NONE
	_sort_button.mouse_default_cursor_shape = Control.CURSOR_POINTING_HAND
	_sort_button.pressed.connect(func() -> void: set_by_name(not by_name))
	tools.add_child(_sort_button)
	_show_sort()
	add_child(tools)
	_box.placeholder_text = "Search quests"
	_box.clear_button_enabled = true
	_box.text_changed.connect(set_search)
	add_child(_box)
	var scroll := ScrollContainer.new()
	scroll.horizontal_scroll_mode = ScrollContainer.SCROLL_MODE_DISABLED
	scroll.size_flags_vertical = Control.SIZE_EXPAND_FILL
	scroll.mouse_filter = Control.MOUSE_FILTER_PASS
	_list.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	_list.add_theme_constant_override("separation", UiTheme.TIGHT)
	scroll.add_child(_list)
	scroll.theme_type_variation = &"Padded"
	scroll.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	add_child(scroll)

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
	for index in FILTERS.size():
		if FILTERS[index][0] == which:
			_filter_box.select(index)
	_rebuild()

func set_by_name(on: bool) -> void:
	by_name = on
	_show_sort()
	_rebuild()

func set_search(text: String) -> void:
	search = text.strip_edges()
	_rebuild()

func _show_sort() -> void:
	_sort_button.text = "A-Z" if by_name else "Status"
	_sort_button.tooltip_text = "Sorted by name. Press to sort by status." if by_name else "Sorted by status. Press to sort by name."

func _visible_entries() -> Array:
	var out := _entries.filter(func(e: Dictionary) -> bool:
		return (filter == "all" or e.state == filter) and (search.is_empty() or search.to_lower() in e.name.to_lower()))
	if by_name:
		out.sort_custom(func(a: Dictionary, b: Dictionary) -> bool: return a.name.naturalnocasecmp_to(b.name) < 0)
	return out

func _rebuild() -> void:
	for child: Node in _list.get_children():
		_list.remove_child(child)
		child.queue_free()
	_buttons.clear()
	_pin_buttons.clear()
	_shown = []
	var shown := _visible_entries()
	if shown.is_empty():
		var note := Label.new()
		note.text = "No quests match." if not _entries.is_empty() else "No quests yet."
		note.theme_type_variation = &"Note"
		_list.add_child(note)
	for entry: Dictionary in shown:
		_shown.append(entry.name)
		_add_row(entry)

func _add_row(entry: Dictionary) -> void:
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
	var button := Button.new()
	button.text = entry.name
	button.alignment = HORIZONTAL_ALIGNMENT_LEFT
	button.text_overrun_behavior = TextServer.OVERRUN_TRIM_ELLIPSIS
	button.focus_mode = Control.FOCUS_NONE
	button.mouse_default_cursor_shape = Control.CURSOR_POINTING_HAND
	button.tooltip_text = "%s\n%s" % [entry.name, ABOUT[entry.state]]
	for style: StringName in [&"font_color", &"font_hover_color", &"font_pressed_color"]:
		button.add_theme_color_override(style, COLORS[entry.state])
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
	_list.add_child(row)
	_buttons[entry.name] = button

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
