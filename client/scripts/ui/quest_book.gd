extends "res://scripts/ui/board.gd"
## The quest book: the quests down the left, and of the one picked, who asked, what has happened and what to do now.

const JournalPanel := preload("res://scripts/ui/journal_panel.gd")

const SIZE := Vector2(680, 460)
const LIST_WIDTH := 210.0

## The pin on the list or the page was pressed.
signal pin_toggled(quest: String)

var _list := JournalPanel.new()
var _pins: Array = []
var _pin: Button
var _page := VBoxContainer.new()
var _entries: Array = []
var _open := ""  # the quest on the page

func _init() -> void:
	super("Quests", SIZE)
	var columns := HBoxContainer.new()
	columns.add_theme_constant_override(&"separation", UiTheme.PAD)
	columns.size_flags_vertical = Control.SIZE_EXPAND_FILL
	body.add_child(columns)
	_list.custom_minimum_size.x = LIST_WIDTH
	_list.picked.connect(show_quest)
	_list.pin_toggled.connect(func(quest: String) -> void: pin_toggled.emit(quest))
	columns.add_child(_list)
	var scroll := ScrollContainer.new()
	scroll.horizontal_scroll_mode = ScrollContainer.SCROLL_MODE_DISABLED
	scroll.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	_page.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	_page.add_theme_constant_override(&"separation", UiTheme.GAP)
	scroll.add_child(_page)
	columns.add_child(scroll)

## `entries` as `quest_guide.journal()` gives them; the open page follows them.
func show_quests(entries: Array) -> void:
	if entries == _entries:
		return
	_entries = entries
	_list.show_quests(entries)
	_write()

## The names pinned to the tracker.
func set_pins(pins: Array) -> void:
	_pins = pins.duplicate()
	_list.set_pins(pins)
	_write()

## Open the book at `quest`.
func show_quest(quest: String) -> void:
	_open = quest
	_write()
	open()

## What is written on the page, for tests.
func page() -> PackedStringArray:
	var out := PackedStringArray()
	for label: Node in _page.find_children("*", "Label", true, false):
		out.append(label.text)
	return out

## The pin button on the open page, or null.
func page_pin() -> Button:
	return _pin if is_instance_valid(_pin) and _pin.is_inside_tree() else null

func _write() -> void:
	for child: Node in _page.get_children():
		_page.remove_child(child)
		child.queue_free()
	for entry: Dictionary in _entries:
		if entry.name != _open:
			continue
		var head := HBoxContainer.new()
		var title := Label.new()
		title.text = entry.name
		title.size_flags_horizontal = Control.SIZE_EXPAND_FILL
		title.add_theme_color_override(&"font_color", JournalPanel.COLORS[entry.state])
		head.add_child(title)
		_pin = Button.new()
		_pin.toggle_mode = true
		_pin.focus_mode = Control.FOCUS_NONE
		_pin.mouse_default_cursor_shape = Control.CURSOR_POINTING_HAND
		var pinned := _pins.has(entry.name)
		_pin.set_pressed_no_signal(pinned)
		_pin.text = "Unpin" if pinned else "Pin"
		_pin.tooltip_text = "Take this quest off the tracker." if pinned else "Follow this quest on the tracker."
		_pin.pressed.connect(func() -> void: pin_toggled.emit(entry.name))
		_pin.visible = entry.state != "done"
		head.add_child(_pin)
		_page.add_child(head)
		var standing: String = JournalPanel.ABOUT[entry.state]
		_add(standing if entry.giver == "" else "%s. For %s." % [standing, entry.giver], UiTheme.DIM, UiTheme.FONT_SMALL)
		for line: String in entry.log:
			_add(line, UiTheme.TEXT, UiTheme.FONT_SMALL)
		if entry.state != "done":
			var box := PanelContainer.new()
			box.theme_type_variation = &"Notice"
			var next := Label.new()
			next.text = "Next: " + entry.text if entry.state == "active" else entry.text
			next.autowrap_mode = TextServer.AUTOWRAP_WORD_SMART
			next.add_theme_color_override(&"font_color", UiTheme.AMBER)
			next.add_theme_font_size_override(&"font_size", UiTheme.FONT_SMALL)
			box.add_child(next)
			_page.add_child(box)

func _add(text: String, color: Color, size_px: int) -> void:
	var label := Label.new()
	label.text = text
	label.autowrap_mode = TextServer.AUTOWRAP_WORD_SMART
	label.add_theme_color_override(&"font_color", color)
	label.add_theme_font_size_override(&"font_size", size_px)
	_page.add_child(label)
