extends Control
## XP gains: one pill per skill at the top centre of the game view, whose total grows while you work and fades a few
## seconds after the last gain.

const UiTheme := preload("res://scripts/ui/ui_theme.gd")
const SkillIcon := preload("res://scripts/ui/skill_icon.gd")
const Accessibility := preload("res://scripts/ui/accessibility.gd")
const FONT_SIZE := 18
const SECONDS := 3.0
const FADE := 0.6
const TOP := 16.0
const ICON := 26.0
## Each gain also glides up from a quarter of the way down the view toward the pills, fading as it goes.
const START := 0.25
const GLIDE := 1.6
const GLIDE_RISE := 90.0

var _row := HBoxContainer.new()
var _gliding := 0
var _pills := {}  # skill -> {panel, label, total, left}

func _init() -> void:
	set_anchors_preset(Control.PRESET_FULL_RECT)
	mouse_filter = Control.MOUSE_FILTER_IGNORE
	_row.mouse_filter = Control.MOUSE_FILTER_IGNORE
	_row.set_anchors_preset(Control.PRESET_CENTER_TOP)
	_row.grow_horizontal = Control.GROW_DIRECTION_BOTH
	_row.offset_top = TOP
	_row.add_theme_constant_override("separation", UiTheme.GAP)
	add_child(_row)
	set_process(false)

## Add `amount` to the pill for `skill`, making it if it has faded.
func add(skill: String, amount: int) -> void:
	var pill: Dictionary = _pills.get(skill, {})
	if pill.is_empty():
		var panel := PanelContainer.new()
		panel.theme = UiTheme.theme()
		panel.theme_type_variation = &"Notice"
		panel.mouse_filter = Control.MOUSE_FILTER_IGNORE
		var label := Label.new()
		label.mouse_filter = Control.MOUSE_FILTER_IGNORE
		label.add_theme_font_size_override("font_size", FONT_SIZE)
		label.add_theme_color_override("font_color", UiTheme.AMBER)
		label.add_theme_color_override("font_outline_color", UiTheme.OUTLINE)
		label.add_theme_constant_override("outline_size", 4)
		var box := HBoxContainer.new()
		box.mouse_filter = Control.MOUSE_FILTER_IGNORE
		box.add_theme_constant_override("separation", UiTheme.GAP)
		box.add_child(SkillIcon.new(skill, ICON, UiTheme.AMBER))
		box.add_child(label)
		panel.add_child(box)
		_row.add_child(panel)
		pill = {"panel": panel, "label": label, "total": 0, "left": 0.0}
		_pills[skill] = pill
	_glide(amount)
	pill.total += amount
	pill.left = SECONDS
	pill.label.text = "+%d" % pill.total
	pill.panel.tooltip_text = skill
	pill.panel.modulate.a = 1.0
	set_process(true)

func _process(delta: float) -> void:
	for skill: String in _pills.keys():
		var pill: Dictionary = _pills[skill]
		pill.left -= delta
		if pill.left <= 0.0:
			pill.panel.queue_free()
			_pills.erase(skill)
		elif pill.left < FADE:
			pill.panel.modulate.a = pill.left / FADE
	if _pills.is_empty():
		set_process(false)

## What is showing now, as "Skill +total".
func texts() -> Array:
	return _pills.keys().map(func(k: String) -> String: return "%s %s" % [k, _pills[k].label.text])

func _glide(amount: int) -> void:
	var label := Label.new()
	label.text = "+%d xp" % amount
	label.mouse_filter = Control.MOUSE_FILTER_IGNORE
	label.add_theme_font_size_override("font_size", FONT_SIZE)
	label.add_theme_color_override("font_color", UiTheme.TEXT)
	label.add_theme_color_override("font_outline_color", UiTheme.OUTLINE)
	label.add_theme_constant_override("outline_size", 4)
	add_child(label)
	var view := get_viewport_rect().size
	var at := Vector2((view.x - label.get_minimum_size().x) / 2.0, view.y * START)
	# A few gains at once fan out sideways a little so they can be read.
	at.x += (_gliding % 3 - 1) * 70.0
	_gliding += 1
	label.position = at
	var tween := label.create_tween()
	if not Accessibility.reduced_motion:
		tween.tween_property(label, "position:y", at.y - GLIDE_RISE, GLIDE).set_ease(Tween.EASE_OUT)
	tween.parallel().tween_property(label, "modulate:a", 0.0, GLIDE * 0.5).set_delay(GLIDE * 0.5)
	tween.tween_callback(label.queue_free)

## Gains still gliding.
func gliding() -> int:
	return get_children().filter(func(n: Node) -> bool: return n is Label and not n.is_queued_for_deletion()).size()
