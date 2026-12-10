extends "res://scripts/ui/board.gd"
## The quest book: the quests down the left, and of the one picked, who asked, what has happened and what to do now.

const JournalPanel := preload("res://scripts/ui/journal_panel.gd")

const SIZE := Vector2(680, 460)
const LIST_WIDTH := 210.0

var _list := JournalPanel.new()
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

## Open the book at `quest`.
func show_quest(quest: String) -> void:
	_open = quest
	_write()
	open()

## What is written on the page, for tests.
func page() -> PackedStringArray:
	var out := PackedStringArray()
	for label: Label in _page.get_children():
		out.append(label.text)
	return out

func _write() -> void:
	for child: Node in _page.get_children():
		_page.remove_child(child)
		child.queue_free()
	for entry: Dictionary in _entries:
		if entry.name != _open:
			continue
		_add(entry.name, JournalPanel.COLORS[entry.state], UiTheme.FONT)
		var standing: String = JournalPanel.ABOUT[entry.state]
		_add(standing if entry.giver == "" else "%s. For %s." % [standing, entry.giver], UiTheme.DIM, UiTheme.FONT_SMALL)
		for line: String in entry.log:
			_add(line, UiTheme.TEXT, UiTheme.FONT_SMALL)
		if entry.state != "done":
			_add("Next: " + entry.text if entry.state == "active" else entry.text, UiTheme.AMBER, UiTheme.FONT_SMALL)

func _add(text: String, color: Color, size_px: int) -> void:
	var label := Label.new()
	label.text = text
	label.autowrap_mode = TextServer.AUTOWRAP_WORD_SMART
	label.add_theme_color_override(&"font_color", color)
	label.add_theme_font_size_override(&"font_size", size_px)
	_page.add_child(label)
