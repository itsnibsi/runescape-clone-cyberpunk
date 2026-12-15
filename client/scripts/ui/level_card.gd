extends Control
## A level gained: a LEVEL UP plaque high in the middle of the screen with the skill's ring under it holding the new level,
## sparks thrown up behind it, and what the new level opens listed below. It never takes input from the world (a click on
## the card itself dismisses it). Levels of one skill gained together are one card; different skills queue.
## Milestone levels burn longer and throw more sparks; level 99 waits for a click.

const UiTheme := preload("res://scripts/ui/ui_theme.gd")
const SkillIcon := preload("res://scripts/ui/skill_icon.gd")
const Accessibility := preload("res://scripts/ui/accessibility.gd")

const TOP := 96.0
const WIDTH := 300.0
const RIBBON := 44.0
const RING := 132.0
const OVERLAP := 14.0
const SECONDS := 5.0
const MILESTONE_SECONDS := 8.0
const MILESTONES := [10, 25, 50, 75, 99]
const MAX_LEVEL := 99
const FADE_IN := 0.2
const FADE_OUT := 0.4
const LINES := 4

## As `ContentLibrary.unlocks()` gives them: `{skill, level, name}`.
var unlocks: Array = []

var _card := Control.new()
var _ribbon := Control.new()
var _title := Label.new()
var _ring := Control.new()
var _icon: Control
var _level := Label.new()
var _from := Label.new()
var _opens := PanelContainer.new()
var _opens_text := Label.new()
var _sparks := CPUParticles2D.new()
var _current := {}  # {skill, from, to}
var _waiting: Array = []
var _left := 0.0
var _held := 0.0  # how long this one stays, 0 for until clicked
var _age := 0.0

func _init() -> void:
	theme = UiTheme.theme()
	visible = false
	set_anchors_preset(Control.PRESET_FULL_RECT)
	mouse_filter = Control.MOUSE_FILTER_IGNORE
	_card.set_anchors_preset(Control.PRESET_CENTER_TOP)
	_card.offset_left = -WIDTH / 2.0
	_card.offset_right = WIDTH / 2.0
	_card.offset_top = TOP
	_card.mouse_filter = Control.MOUSE_FILTER_STOP
	_card.mouse_default_cursor_shape = Control.CURSOR_POINTING_HAND
	_card.gui_input.connect(_on_input)
	add_child(_card)
	var rows := VBoxContainer.new()
	rows.add_theme_constant_override("separation", UiTheme.TIGHT)
	rows.mouse_filter = Control.MOUSE_FILTER_IGNORE
	_card.add_child(rows)
	# The plaque is drawn a little taller than its slot, so the ring sits over its lower edge.
	_ribbon.custom_minimum_size = Vector2(WIDTH, RIBBON - OVERLAP)
	_ribbon.mouse_filter = Control.MOUSE_FILTER_IGNORE
	_ribbon.draw.connect(_draw_ribbon)
	_title.text = "LEVEL UP"
	_title.theme_type_variation = &"Title"
	_title.add_theme_font_size_override("font_size", 26)
	_title.add_theme_color_override("font_color", UiTheme.AMBER)
	_title.set_anchors_preset(Control.PRESET_FULL_RECT)
	_title.offset_bottom = OVERLAP
	_title.horizontal_alignment = HORIZONTAL_ALIGNMENT_CENTER
	_title.vertical_alignment = VERTICAL_ALIGNMENT_CENTER
	_title.mouse_filter = Control.MOUSE_FILTER_IGNORE
	_ribbon.add_child(_title)
	_ring.custom_minimum_size = Vector2(WIDTH, RING)
	_ring.mouse_filter = Control.MOUSE_FILTER_IGNORE
	_ring.draw.connect(_draw_ring)
	_level.theme_type_variation = &"Title"
	_level.add_theme_font_size_override("font_size", 64)
	_level.add_theme_color_override("font_color", UiTheme.AMBER)
	_level.add_theme_color_override("font_outline_color", UiTheme.OUTLINE)
	_level.add_theme_constant_override("outline_size", 8)
	_level.set_anchors_preset(Control.PRESET_FULL_RECT)
	_level.horizontal_alignment = HORIZONTAL_ALIGNMENT_CENTER
	_level.vertical_alignment = VERTICAL_ALIGNMENT_CENTER
	_level.mouse_filter = Control.MOUSE_FILTER_IGNORE
	_ring.add_child(_level)
	_from.add_theme_font_size_override("font_size", UiTheme.FONT_SMALL)
	_from.add_theme_color_override("font_color", UiTheme.DIM)
	_from.horizontal_alignment = HORIZONTAL_ALIGNMENT_CENTER
	_from.mouse_filter = Control.MOUSE_FILTER_IGNORE
	_opens.theme_type_variation = &"Notice"
	_opens.mouse_filter = Control.MOUSE_FILTER_IGNORE
	_opens_text.horizontal_alignment = HORIZONTAL_ALIGNMENT_CENTER
	_opens_text.add_theme_font_size_override("font_size", UiTheme.FONT_SMALL)
	_opens_text.mouse_filter = Control.MOUSE_FILTER_IGNORE
	_opens.add_child(_opens_text)
	for node: Control in [_ribbon, _ring, _from, _opens]:
		rows.add_child(node)
	_sparks.emitting = false
	_sparks.one_shot = true
	_sparks.lifetime = 1.3
	_sparks.explosiveness = 0.95
	_sparks.direction = Vector2(0.0, -1.0)
	_sparks.spread = 80.0
	_sparks.initial_velocity_min = 150.0
	_sparks.initial_velocity_max = 340.0
	_sparks.gravity = Vector2(0.0, 540.0)
	_sparks.scale_amount_min = 2.0
	_sparks.scale_amount_max = 4.5
	var ramp := Gradient.new()
	ramp.set_color(0, Color(1.0, 0.95, 0.75))
	ramp.set_color(1, Color(UiTheme.AMBER, 0.0))
	ramp.add_point(0.35, UiTheme.AMBER)
	_sparks.color_ramp = ramp
	_sparks.position = Vector2(WIDTH / 2.0, RIBBON - OVERLAP + UiTheme.TIGHT + RING / 2.0)
	_card.add_child(_sparks)
	set_process(false)

## `skill` has reached `level`. The same skill's card, up or waiting, takes it as a further level.
func announce(skill: String, level: int) -> void:
	if _current.get("skill", "") == skill:
		_current.to = maxi(_current.to, level)
		_show()
		_spark(false)
		return
	for entry: Dictionary in _waiting:
		if entry.skill == skill:
			entry.to = maxi(entry.to, level)
			return
	_waiting.append({"skill": skill, "from": level - 1, "to": level})
	if not visible:
		_next()

## "Skill|level|from", or "" while nothing is up; for tests.
func text() -> String:
	return "" if not visible else "%s|%d|%d" % [_current.skill, _current.to, _current.from]

func waiting() -> int:
	return _waiting.size()

## What the card lists as opened, one entry a line, for tests.
func opens() -> PackedStringArray:
	return PackedStringArray(_opens_text.text.split("\n")) if _opens.visible else PackedStringArray()

func covers(point: Vector2) -> bool:
	return visible and _card.get_global_rect().has_point(point)

## Whether the card now up stays until it is clicked.
func waits_for_click() -> bool:
	return visible and _held == 0.0

## Keep the card up until it is clicked, whatever its level (the gallery shows it so).
func hold() -> void:
	_held = 0.0

func dismiss() -> void:
	if not visible:
		return
	visible = false
	set_process(false)
	_current = {}
	_next()

func _next() -> void:
	if _waiting.is_empty():
		return
	_current = _waiting.pop_front()
	visible = true
	_age = 0.0
	_show()
	_spark(true)
	set_process(true)

func _show() -> void:
	var skill: String = _current.skill
	var to: int = _current.to
	var from: int = _current.from
	_level.text = str(to)
	_from.text = "%s: %d to %d" % [skill, from, to] if to - from > 1 else skill
	if _icon != null:
		_ring.remove_child(_icon)
		_icon.queue_free()
	_icon = SkillIcon.new(skill, 72.0, Color(UiTheme.AMBER, 0.22))
	_icon.position = Vector2((WIDTH - 72.0) / 2.0, (RING - 72.0) / 2.0)
	_ring.add_child(_icon)
	_ring.move_child(_icon, 0)
	var lines := PackedStringArray()
	for unlock: Dictionary in unlocks:
		if unlock.skill == skill and unlock.level > from and unlock.level <= to:
			lines.append("Level %d: %s" % [unlock.level, unlock.name])
	if lines.size() > LINES:
		lines = lines.slice(0, LINES - 1)
		lines.append("and more")
	_opens_text.text = "\n".join(lines)
	_opens.visible = not lines.is_empty()
	_card.reset_size()
	_card.offset_left = -WIDTH / 2.0
	_card.offset_right = WIDTH / 2.0
	_card.offset_top = TOP
	var milestone := _milestone()
	_held = 0.0 if to >= MAX_LEVEL else (MILESTONE_SECONDS if milestone else SECONDS)
	_left = _held
	_ring.queue_redraw()

func _milestone() -> bool:
	return MILESTONES.any(func(m: int) -> bool: return m > _current.from and m <= _current.to)

func _spark(first: bool) -> void:
	if Accessibility.reduced_motion:
		return
	_sparks.amount = 120 if _milestone() else (40 if first else 20)
	_sparks.restart()
	_sparks.emitting = true

func _process(delta: float) -> void:
	_age += delta
	var alpha := clampf(_age / FADE_IN, 0.0, 1.0)
	if _held > 0.0:
		_left -= delta
		alpha = minf(alpha, clampf(_left / FADE_OUT, 0.0, 1.0))
		if _left <= 0.0:
			dismiss()
			return
	_card.modulate.a = alpha

func _on_input(event: InputEvent) -> void:
	if event is InputEventMouseButton and event.pressed and event.button_index == MOUSE_BUTTON_LEFT:
		_card.accept_event()
		dismiss()

## A dark plaque with a thin amber rule and a diamond at each end.
func _draw_ribbon() -> void:
	var rect := Rect2(Vector2(14.0, 2.0), Vector2(WIDTH - 28.0, RIBBON - 4.0))
	_ribbon.draw_rect(rect, UiTheme.SCREEN)
	_ribbon.draw_rect(rect, UiTheme.AMBER, false, 2.0)
	_ribbon.draw_rect(rect.grow(-4.0), Color(UiTheme.AMBER, 0.4), false, 1.0)
	var middle := RIBBON / 2.0
	for end: float in [14.0, WIDTH - 14.0]:
		_ribbon.draw_colored_polygon([Vector2(end - 12.0, middle), Vector2(end, middle - 11.0),
			Vector2(end + 12.0, middle), Vector2(end, middle + 11.0)], UiTheme.SCREEN)
		_ribbon.draw_polyline([Vector2(end - 12.0, middle), Vector2(end, middle - 11.0), Vector2(end + 12.0, middle),
			Vector2(end, middle + 11.0), Vector2(end - 12.0, middle)], UiTheme.AMBER, 2.0, true)

## The skill ring: a dark disc in a thick amber band.
func _draw_ring() -> void:
	var middle := Vector2(WIDTH / 2.0, RING / 2.0)
	var radius := RING / 2.0 - 4.0
	_ring.draw_circle(middle, radius, UiTheme.SCREEN)
	_ring.draw_arc(middle, radius, 0.0, TAU, 64, UiTheme.AMBER, 5.0, true)
	_ring.draw_arc(middle, radius - 8.0, 0.0, TAU, 64, Color(UiTheme.AMBER, 0.35), 1.0, true)
