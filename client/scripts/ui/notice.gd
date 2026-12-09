extends Control
## What the game tells you that is not speech, as short notices above the action area: a level you lack, a thing out
## of reach, a level gained, the examine text of what you clicked. The same lines stay in Messages to be read back.

const UiTheme := preload("res://scripts/ui/ui_theme.gd")

## Notices kept on screen at once; a newer one pushes the oldest off.
const MAX := 3
## From the bottom edge, which leaves the ability bar's place free below.
const BOTTOM := 190.0
const WIDTH := 560.0
const SECONDS := 3.0
## Longer than `LONG` characters earns this much more time for each.
const LONG := 60
const SECONDS_PER_CHAR := 0.05
const FADE := 0.4

var _stack := VBoxContainer.new()

func _init() -> void:
	theme = UiTheme.theme()
	set_anchors_preset(Control.PRESET_FULL_RECT)
	mouse_filter = Control.MOUSE_FILTER_IGNORE
	_stack.mouse_filter = Control.MOUSE_FILTER_IGNORE
	_stack.set_anchors_preset(Control.PRESET_CENTER_BOTTOM)
	_stack.grow_horizontal = Control.GROW_DIRECTION_BOTH
	_stack.grow_vertical = Control.GROW_DIRECTION_BEGIN
	_stack.offset_bottom = -BOTTOM
	_stack.add_theme_constant_override("separation", UiTheme.TIGHT)
	add_child(_stack)

## Show `text`; the same words shown again stay one notice with a fresh timer. `lasting` marks the rare good news
## (a level gained) in amber.
func show_text(text: String, lasting := false) -> void:
	for old: Control in _stack.get_children():
		if old.get_meta(&"text") == text:
			_stack.remove_child(old)
			old.queue_free()
	var panel := PanelContainer.new()
	panel.theme_type_variation = &"Notice"
	panel.mouse_filter = Control.MOUSE_FILTER_IGNORE
	panel.size_flags_horizontal = Control.SIZE_SHRINK_CENTER
	panel.set_meta(&"text", text)
	var label := Label.new()
	label.text = text
	label.mouse_filter = Control.MOUSE_FILTER_IGNORE
	label.horizontal_alignment = HORIZONTAL_ALIGNMENT_CENTER
	if lasting:
		label.add_theme_color_override("font_color", UiTheme.AMBER)
	if label.get_minimum_size().x > WIDTH:
		label.autowrap_mode = TextServer.AUTOWRAP_WORD_SMART
		label.custom_minimum_size.x = WIDTH
	panel.add_child(label)
	_stack.add_child(panel)
	while _stack.get_child_count() > MAX:
		var oldest := _stack.get_child(0)
		_stack.remove_child(oldest)
		oldest.queue_free()
	var tween := panel.create_tween()
	tween.tween_interval(seconds_for(text))
	tween.tween_property(panel, "modulate:a", 0.0, FADE)
	tween.tween_callback(panel.queue_free)

## How long a notice with this text stays.
static func seconds_for(text: String) -> float:
	return SECONDS + maxi(text.length() - LONG, 0) * SECONDS_PER_CHAR

## What is showing, oldest first.
func texts() -> Array:
	return _stack.get_children().filter(func(n: Node) -> bool: return not n.is_queued_for_deletion()) \
		.map(func(n: Node) -> String: return n.get_meta(&"text"))
