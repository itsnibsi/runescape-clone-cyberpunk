extends ScrollContainer
## Plain game messages, newest last: fills its window and scrolls. A stand-in until the chat (step 9, part 3).

const KEPT := 50

var _rows := VBoxContainer.new()
var _follow := true  # stay on the newest line

func _init() -> void:
	theme_type_variation = &"Messages"  # padding round the text, from the interface theme
	horizontal_scroll_mode = ScrollContainer.SCROLL_MODE_DISABLED
	mouse_filter = Control.MOUSE_FILTER_PASS
	_rows.mouse_filter = Control.MOUSE_FILTER_IGNORE
	_rows.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	add_child(_rows)
	# The bar learns the new height after layout, so that is when to move to the end.
	var bar := get_v_scroll_bar()
	bar.changed.connect(func() -> void:
		if _follow:
			bar.value = bar.max_value)
	bar.value_changed.connect(func(value: float) -> void: _follow = value >= bar.max_value - bar.page - 1.0)

func add_line(text: String) -> void:
	var label := Label.new()
	label.text = text
	label.autowrap_mode = TextServer.AUTOWRAP_WORD_SMART
	label.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	_rows.add_child(label)
	while _rows.get_child_count() > KEPT:
		var oldest := _rows.get_child(0)
		_rows.remove_child(oldest)
		oldest.queue_free()

func lines() -> PackedStringArray:
	var out := PackedStringArray()
	for label: Label in _rows.get_children():
		out.append(label.text)
	return out
