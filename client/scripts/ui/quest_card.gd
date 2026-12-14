extends Control
## The card for a finished quest: a wide lit billboard in a worn bezel high in the middle of the screen. The quest's name is
## the headline, the ending the small tagline copy, and the rewards sit in a price-tag strip. It waits for the player
## (Continue, Enter, Space or Esc); the world keeps running behind it and answers outside its rectangle. Several queue.

const UiTheme := preload("res://scripts/ui/ui_theme.gd")
const Accessibility := preload("res://scripts/ui/accessibility.gd")

const SIZE := Vector2(660, 250)
const TOP := 150.0
const BEZEL := 10.0
const BOLT := 3.0
const FLICKER := [0.0, 1.0, 0.25, 1.0, 0.55, 1.0]
const FLICKER_STEP := 0.07

## The card was closed (the next, if any, comes up).
signal closed

var _panel := Control.new()
var _kicker := Label.new()
var _headline := Label.new()
var _tagline := Label.new()
var _tags := HFlowContainer.new()
var _rewards := Label.new()
var _none := Label.new()
var _button := Button.new()
var _waiting: Array = []  # entries
var _current := {}

func _init() -> void:
	theme = UiTheme.theme()
	visible = false
	set_anchors_preset(Control.PRESET_FULL_RECT)
	mouse_filter = Control.MOUSE_FILTER_IGNORE
	_panel.custom_minimum_size = SIZE
	_panel.size = SIZE
	_panel.set_anchors_preset(Control.PRESET_CENTER_TOP)
	_panel.offset_left = -SIZE.x / 2.0
	_panel.offset_right = SIZE.x / 2.0
	_panel.offset_top = TOP
	_panel.offset_bottom = TOP + SIZE.y
	_panel.mouse_filter = Control.MOUSE_FILTER_STOP
	_panel.draw.connect(_draw_board)
	add_child(_panel)
	var face := VBoxContainer.new()
	face.set_anchors_preset(Control.PRESET_FULL_RECT)
	face.offset_left = BEZEL + UiTheme.PAD
	face.offset_right = -(BEZEL + UiTheme.PAD)
	face.offset_top = BEZEL + UiTheme.GAP
	face.offset_bottom = -(BEZEL + UiTheme.GAP)
	face.add_theme_constant_override("separation", UiTheme.GAP)
	face.mouse_filter = Control.MOUSE_FILTER_IGNORE
	_panel.add_child(face)
	_kicker.text = "QUEST COMPLETE"
	_kicker.add_theme_font_size_override("font_size", UiTheme.FONT_SMALL)
	_kicker.add_theme_color_override("font_color", UiTheme.DIM)
	_kicker.horizontal_alignment = HORIZONTAL_ALIGNMENT_CENTER
	_headline.theme_type_variation = &"Title"
	_headline.add_theme_font_size_override("font_size", 40)
	_headline.add_theme_color_override("font_color", UiTheme.AMBER)
	_headline.add_theme_color_override("font_outline_color", UiTheme.OUTLINE)
	_headline.add_theme_constant_override("outline_size", 6)
	_headline.horizontal_alignment = HORIZONTAL_ALIGNMENT_CENTER
	_headline.autowrap_mode = TextServer.AUTOWRAP_WORD_SMART
	_tagline.add_theme_color_override("font_color", UiTheme.TEXT)
	_tagline.horizontal_alignment = HORIZONTAL_ALIGNMENT_CENTER
	_tagline.autowrap_mode = TextServer.AUTOWRAP_WORD_SMART
	_rewards.text = "REWARDS"
	_rewards.add_theme_font_size_override("font_size", UiTheme.FONT_SMALL)
	_rewards.add_theme_color_override("font_color", UiTheme.DIM)
	_rewards.horizontal_alignment = HORIZONTAL_ALIGNMENT_CENTER
	_tags.alignment = FlowContainer.ALIGNMENT_CENTER
	_tags.add_theme_constant_override("h_separation", UiTheme.GAP)
	_none.text = "No reward listed."
	_none.theme_type_variation = &"Note"
	_none.horizontal_alignment = HORIZONTAL_ALIGNMENT_CENTER
	_button.text = "Continue"
	_button.focus_mode = Control.FOCUS_NONE
	_button.mouse_default_cursor_shape = Control.CURSOR_POINTING_HAND
	_button.size_flags_horizontal = Control.SIZE_SHRINK_END
	_button.pressed.connect(close)
	for node: Control in [_kicker, _headline, _tagline, _rewards, _tags, _none]:
		node.mouse_filter = Control.MOUSE_FILTER_IGNORE
		face.add_child(node)
	_tagline.size_flags_vertical = Control.SIZE_EXPAND_FILL
	face.add_child(_button)

## Show the card for a finished quest `entry` (as `quest_guide.journal()` gives it), after any already up.
func show_quest(entry: Dictionary) -> void:
	_waiting.append(entry)
	if not visible:
		_next()

## Close the card at once; the next waiting one comes up.
func close() -> void:
	if not visible:
		return
	visible = false
	_current = {}
	closed.emit()
	_next()

## The quest on the card, or "".
func quest() -> String:
	return _current.get("name", "")

## What the card says, as `headline|tagline|rewards, ...`, or "".
func text() -> String:
	return "" if not visible else "%s|%s|%s" % [_headline.text, _tagline.text, ", ".join(_current.rewards)]

func waiting() -> int:
	return _waiting.size()

func covers(point: Vector2) -> bool:
	return visible and _panel.get_global_rect().has_point(point)

func _next() -> void:
	if _waiting.is_empty():
		return
	_current = _waiting.pop_front()
	_headline.text = _current.name
	_tagline.text = _current.ending
	_tagline.visible = not _current.ending.is_empty()
	for tag: Node in _tags.get_children():
		_tags.remove_child(tag)
		tag.queue_free()
	for reward: String in _current.rewards:
		_tags.add_child(_tag(reward))
	_tags.visible = not _current.rewards.is_empty()
	_rewards.visible = _tags.visible
	_none.visible = _current.rewards.is_empty()
	visible = true
	_panel.queue_redraw()
	_switch_on()

func _tag(text: String) -> Control:
	var tag := PanelContainer.new()
	tag.theme_type_variation = &"Notice"
	tag.mouse_filter = Control.MOUSE_FILTER_IGNORE
	var label := Label.new()
	label.text = text
	label.add_theme_color_override("font_color", UiTheme.AMBER)
	label.mouse_filter = Control.MOUSE_FILTER_IGNORE
	tag.add_child(label)
	return tag

## The sign comes on with a short flicker; with reduced motion it is simply there.
func _switch_on() -> void:
	modulate.a = 1.0
	if Accessibility.reduced_motion:
		return
	var tween := create_tween()
	for level: float in FLICKER:
		tween.tween_property(self, "modulate:a", level, 0.0)
		tween.tween_interval(FLICKER_STEP)

func _unhandled_key_input(event: InputEvent) -> void:
	if visible and event is InputEventKey and event.pressed and not event.echo \
			and event.keycode in [KEY_ENTER, KEY_KP_ENTER, KEY_SPACE, KEY_ESCAPE]:
		get_viewport().set_input_as_handled()
		close()

## A worn steel bezel with bolts, around a dark lit face with a thin amber rule inside.
func _draw_board() -> void:
	var rect := Rect2(Vector2.ZERO, _panel.size)
	_panel.draw_rect(rect, UiTheme.BEZEL_BOTTOM)
	_panel.draw_rect(rect, UiTheme.STEEL, false, 2.0)
	var face := rect.grow(-BEZEL)
	_panel.draw_rect(face, UiTheme.SCREEN)
	_panel.draw_rect(face.grow(-4.0), Color(UiTheme.AMBER, 0.55), false, 1.0)
	# A soft glow from the top of the face, as if lit from behind.
	_panel.draw_rect(Rect2(face.position, Vector2(face.size.x, 34.0)), Color(UiTheme.AMBER, 0.06))
	for corner: Vector2 in [rect.position, Vector2(rect.end.x, rect.position.y), Vector2(rect.position.x, rect.end.y), rect.end]:
		var at := corner + Vector2(BEZEL / 2.0, BEZEL / 2.0) * Vector2(1.0 if corner.x == rect.position.x else -1.0,
			1.0 if corner.y == rect.position.y else -1.0)
		_panel.draw_circle(at, BOLT, UiTheme.HIGHLIGHT)
