extends ScrollContainer
## The Tracker window: a card for each pinned quest that is not yet done, a coloured stripe and a number badge on the left. One card is open
## (title, next step, a bar through the quest's steps, who it is for); the rest are one line. Pressing a card opens it.

const UiTheme := preload("res://scripts/ui/ui_theme.gd")
const Card := preload("res://scripts/ui/widgets/card.gd")
const Meter := preload("res://scripts/ui/widgets/meter.gd")
const JournalPanel := preload("res://scripts/ui/journal_panel.gd")

const STRIPE := 4.0
const BADGE := 22.0
const BAR := 4.0

## The cross on a card was pressed: take the quest off the tracker.
signal unpinned(quest: String)
## A card's title was pressed with the book in mind (double use: open the quest book at it).
signal book_requested(quest: String)
## A card was opened (the others close).
signal opened(quest: String)
## The cards take more or less room than before: the window fits itself to `wanted_height`.
signal height_changed

var _list := VBoxContainer.new()
var _entries: Array = []  # the pinned entries, in pin order
var _open := ""
var _built := false
var _cards := {}  # quest -> card

func _init() -> void:
	theme = UiTheme.theme()
	theme_type_variation = &"Padded"
	horizontal_scroll_mode = ScrollContainer.SCROLL_MODE_DISABLED
	mouse_filter = Control.MOUSE_FILTER_PASS
	_list.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	_list.add_theme_constant_override("separation", UiTheme.TIGHT)
	add_child(_list)
	_list.minimum_size_changed.connect(height_changed.emit)

## How tall the cards are together: a window alone in its frame is no taller than this.
func wanted_height() -> float:
	var padding := get_theme_stylebox(&"panel")
	return _list.get_combined_minimum_size().y + (padding.get_minimum_size().y if padding != null else 0.0)

## `entries` as `quest_guide.journal()` gives them and `pins`, the quest names in the order pinned. The open card stays open
## while it is pinned; else the first one opens.
func show_quests(entries: Array, pins: Array) -> void:
	var pinned: Array = []
	for name: String in pins:
		for entry: Dictionary in entries:
			# A finished quest has nothing left to follow, so it has no card even if still named.
			if entry.name == name and entry.state != "done":
				pinned.append(entry)
	if _built and pinned == _entries:
		return
	_entries = pinned
	if not _entries.any(func(e: Dictionary) -> bool: return e.name == _open):
		_open = "" if _entries.is_empty() else _entries[0].name
	_build()

## Open `quest`'s card and close the rest.
func open_card(quest: String) -> void:
	if _open == quest or not _entries.any(func(e: Dictionary) -> bool: return e.name == quest):
		return
	_open = quest
	_build()
	opened.emit(quest)

func open_quest() -> String:
	return _open

## One line a card, "number title: next step" (or what is open, fuller), for tests.
func lines() -> PackedStringArray:
	var out := PackedStringArray()
	for index in _entries.size():
		var entry: Dictionary = _entries[index]
		out.append("%d %s: %s%s" % [index + 1, entry.name, _next(entry), " (open)" if entry.name == _open else ""])
	return out

func card(quest: String) -> Control:
	return _cards.get(quest)

## How far through its steps the open card's bar reads, 0 to 1.
func progress_of(entry: Dictionary) -> float:
	if entry.has("progress"):
		return entry.progress
	if entry.state == "done":
		return 1.0
	return 0.0 if entry.steps <= 0 or entry.step <= 0 else clampf(float(entry.step - 1) / float(entry.steps), 0.0, 1.0)

func _next(entry: Dictionary) -> String:
	return entry.text if entry.state != "done" else "Done"

func _build() -> void:
	_built = true
	for child: Node in _list.get_children():
		_list.remove_child(child)
		child.queue_free()
	_cards.clear()
	if _entries.is_empty():
		var note := Label.new()
		note.text = "Nothing pinned. Pin a quest in the journal to follow it here."
		note.theme_type_variation = &"Note"
		note.autowrap_mode = TextServer.AUTOWRAP_WORD_SMART
		_list.add_child(note)
		return
	for index in _entries.size():
		_add_card(_entries[index], index + 1)

func _add_card(entry: Dictionary, number: int) -> void:
	var color: Color = JournalPanel.COLORS[entry.state]
	var is_open: bool = entry.name == _open
	var row := HBoxContainer.new()
	row.mouse_filter = Control.MOUSE_FILTER_IGNORE
	row.add_theme_constant_override("separation", UiTheme.GAP)
	var stripe := ColorRect.new()
	stripe.color = color
	stripe.custom_minimum_size = Vector2(STRIPE, 0)
	stripe.mouse_filter = Control.MOUSE_FILTER_IGNORE
	row.add_child(stripe)
	var badge := Label.new()
	badge.text = str(number)
	badge.custom_minimum_size = Vector2(BADGE, 0)
	badge.horizontal_alignment = HORIZONTAL_ALIGNMENT_CENTER
	badge.vertical_alignment = VERTICAL_ALIGNMENT_TOP
	badge.add_theme_color_override("font_color", color)
	badge.mouse_filter = Control.MOUSE_FILTER_IGNORE
	row.add_child(badge)
	var body := VBoxContainer.new()
	body.mouse_filter = Control.MOUSE_FILTER_IGNORE
	body.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	body.add_theme_constant_override("separation", UiTheme.TIGHT)
	if is_open:
		body.add_child(_text(entry.name, UiTheme.TEXT, UiTheme.FONT, false))
		body.add_child(_text(_next(entry), UiTheme.AMBER, UiTheme.FONT_SMALL, true))
		body.add_child(_bar(progress_of(entry), color))
		if entry.giver != "":
			body.add_child(_text("For %s." % entry.giver, UiTheme.DIM, UiTheme.FONT_SMALL, true))
	else:
		body.add_child(_text("%s: %s" % [entry.name, _next(entry)], UiTheme.TEXT, UiTheme.FONT_SMALL, false))
	row.add_child(body)
	var cross := Button.new()
	cross.text = "x"
	cross.flat = true
	cross.focus_mode = Control.FOCUS_NONE
	cross.tooltip_text = "Unpin"
	cross.mouse_default_cursor_shape = Control.CURSOR_POINTING_HAND
	cross.size_flags_vertical = Control.SIZE_SHRINK_BEGIN
	cross.pressed.connect(func() -> void: unpinned.emit(entry.name))
	row.add_child(cross)
	var card := Card.make(row, Control.MOUSE_FILTER_STOP)
	card.mouse_default_cursor_shape = Control.CURSOR_POINTING_HAND
	card.tooltip_text = "%s\n%s\nPress to open; the cross unpins." % [entry.name, JournalPanel.ABOUT[entry.state]]
	card.gui_input.connect(func(event: InputEvent) -> void:
		if event is InputEventMouseButton and event.pressed and event.button_index == MOUSE_BUTTON_LEFT:
			if _open == entry.name:
				book_requested.emit(entry.name)
			else:
				open_card(entry.name))

	_list.add_child(card)
	_cards[entry.name] = card

func _text(text: String, color: Color, size_px: int, wrap: bool) -> Label:
	var label := Label.new()
	label.text = text
	label.mouse_filter = Control.MOUSE_FILTER_IGNORE
	label.add_theme_color_override("font_color", color)
	label.add_theme_font_size_override("font_size", size_px)
	if wrap:
		label.autowrap_mode = TextServer.AUTOWRAP_WORD_SMART
	else:
		label.clip_text = true
		label.text_overrun_behavior = TextServer.OVERRUN_TRIM_ELLIPSIS
	return label

func _bar(progress: float, color: Color) -> Control:
	return Meter.make(progress, color, BAR)
