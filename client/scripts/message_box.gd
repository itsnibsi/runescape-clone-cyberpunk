extends PanelContainer
## Plain game messages, bottom-left, newest last. A stand-in until the chat window (step 9). Clicks pass through it.

const KEPT := 6
const WIDTH := 460.0

var _rows := VBoxContainer.new()

func _init() -> void:
	var style := StyleBoxFlat.new()
	style.bg_color = Color(0.10, 0.09, 0.08, 0.82)
	style.set_content_margin_all(8.0)
	add_theme_stylebox_override(&"panel", style)
	mouse_filter = Control.MOUSE_FILTER_IGNORE
	_rows.mouse_filter = Control.MOUSE_FILTER_IGNORE
	add_child(_rows)
	set_anchors_preset(Control.PRESET_BOTTOM_LEFT)
	grow_vertical = Control.GROW_DIRECTION_BEGIN
	offset_left = 12.0
	offset_bottom = -12.0
	offset_top = -12.0
	custom_minimum_size.x = WIDTH
	visible = false

func add_line(text: String) -> void:
	var label := Label.new()
	label.text = text
	label.autowrap_mode = TextServer.AUTOWRAP_WORD_SMART
	label.custom_minimum_size.x = WIDTH - 16.0
	_rows.add_child(label)
	while _rows.get_child_count() > KEPT:
		var oldest := _rows.get_child(0)
		_rows.remove_child(oldest)
		oldest.queue_free()
	visible = true

func lines() -> PackedStringArray:
	var out := PackedStringArray()
	for label: Label in _rows.get_children():
		out.append(label.text)
	return out
