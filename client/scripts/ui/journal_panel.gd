extends ScrollContainer
## The Journal window: each quest with who asked, what has happened, and what to do now or where to take it up.

const UiTheme := preload("res://scripts/ui/ui_theme.gd")

var _list := VBoxContainer.new()
var _entries: Array = []

func _init() -> void:
	theme = UiTheme.theme()
	theme_type_variation = &"Padded"
	horizontal_scroll_mode = ScrollContainer.SCROLL_MODE_DISABLED
	mouse_filter = Control.MOUSE_FILTER_PASS
	_list.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	_list.add_theme_constant_override("separation", UiTheme.TIGHT)
	add_child(_list)

## `entries` as `quest_guide.journal()` gives them.
func show_quests(entries: Array) -> void:
	if entries == _entries:
		return
	_entries = entries
	for child: Node in _list.get_children():
		_list.remove_child(child)
		child.queue_free()
	for entry: Dictionary in entries:
		var card := PanelContainer.new()
		card.theme_type_variation = &"Card"
		card.mouse_filter = Control.MOUSE_FILTER_PASS
		var box := VBoxContainer.new()
		box.mouse_filter = Control.MOUSE_FILTER_IGNORE
		box.add_theme_constant_override("separation", UiTheme.TIGHT)
		box.add_child(_wrapped(entry.name, UiTheme.AMBER if entry.state == "active" else UiTheme.TEXT, UiTheme.FONT))
		if entry.giver != "":
			box.add_child(_wrapped("For " + entry.giver, UiTheme.DIM, UiTheme.FONT_SMALL))
		for line: String in entry.log:
			box.add_child(_wrapped(line, UiTheme.DIM, UiTheme.FONT_SMALL))
		var now: String = "Now: " + entry.text if entry.state == "active" else entry.text
		box.add_child(_wrapped(now, UiTheme.TEXT if entry.state == "active" else UiTheme.DIM, UiTheme.FONT_SMALL))
		card.add_child(box)
		_list.add_child(card)

## What the window says, a line a quest; for tests.
func lines() -> PackedStringArray:
	var out := PackedStringArray()
	for entry: Dictionary in _entries:
		out.append("%s: %s" % [entry.name, entry.text])
	return out

## What has happened in each quest, for tests.
func log_of(index: int) -> PackedStringArray:
	return _entries[index].log

func _wrapped(text: String, color: Color, size_px: int) -> Label:
	var label := Label.new()
	label.text = text
	label.autowrap_mode = TextServer.AUTOWRAP_WORD_SMART
	label.add_theme_color_override("font_color", color)
	label.add_theme_font_size_override("font_size", size_px)
	return label
