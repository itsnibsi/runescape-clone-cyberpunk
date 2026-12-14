extends Control
## XP gains: one ring per skill at the top centre of the game view. The ring fills towards the next level with the skill's
## picture and level inside; hovering it gives XP, XP to go and the next unlock. Each gain floats up below its ring.
## Floaters last a couple of seconds; the ring stays about 10 s after your last XP, and not while the pointer is on it, so it does not keep popping in and out.

const UiTheme := preload("res://scripts/ui/ui_theme.gd")
const SkillIcon := preload("res://scripts/ui/skill_icon.gd")
const Accessibility := preload("res://scripts/ui/accessibility.gd")
const FONT_SIZE := 18
const RING_SECONDS := 10.0
const FADE := 0.6
const TOP := 16.0
const RING := 60.0
const RING_WIDTH := 4.0
const ICON := 18.0
## Each gain floats up from just below its ring, fading as it goes.
const GLIDE := 2.5
const GLIDE_RISE := 36.0
const GLIDE_GAP := 22.0

## Looks up a skill's hover text (the Skills window's), or null while there is none.
var tips: Callable

var _row := HBoxContainer.new()
var _gliding := 0
var _rings := {}  # skill -> {ring, total, left, level, progress}
var _known := {}  # skill -> the skill dictionary last sent by the server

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

## The skills as `GameConnection` lists them (`name`, `level`, `xp`, `floor`, `next`). Rings already showing follow along.
func set_skills(skills: Array) -> void:
	for skill: Dictionary in skills:
		_known[skill.name] = skill
	for name: String in _rings.keys():
		_refresh(name)

## Add `amount` to the ring for `skill`, making it if it has faded.
func add(skill: String, amount: int) -> void:
	var entry: Dictionary = _rings.get(skill, {})
	if entry.is_empty():
		entry = _make_ring(skill)
		_rings[skill] = entry
	entry.total += amount
	entry.left = RING_SECONDS
	entry.ring.modulate.a = 1.0
	_refresh(skill)
	_glide.call_deferred(entry.ring, amount)
	set_process(true)

func _make_ring(skill: String) -> Dictionary:
	var ring := Control.new()
	ring.custom_minimum_size = Vector2(RING, RING)
	ring.mouse_filter = Control.MOUSE_FILTER_PASS
	var level := Label.new()
	level.mouse_filter = Control.MOUSE_FILTER_IGNORE
	level.horizontal_alignment = HORIZONTAL_ALIGNMENT_CENTER
	level.add_theme_font_size_override("font_size", UiTheme.FONT)
	level.add_theme_color_override("font_color", UiTheme.AMBER)
	level.add_theme_color_override("font_outline_color", UiTheme.OUTLINE)
	level.add_theme_constant_override("outline_size", 4)
	var inside := VBoxContainer.new()
	inside.mouse_filter = Control.MOUSE_FILTER_IGNORE
	inside.set_anchors_preset(Control.PRESET_FULL_RECT)
	inside.alignment = BoxContainer.ALIGNMENT_CENTER
	inside.add_theme_constant_override("separation", -2)
	var icon := SkillIcon.new(skill, ICON, UiTheme.AMBER)
	icon.size_flags_horizontal = Control.SIZE_SHRINK_CENTER
	inside.add_child(icon)
	inside.add_child(level)
	ring.add_child(inside)
	var entry := {"ring": ring, "total": 0, "left": 0.0, "level": level, "progress": 0.0, "hover": false}
	ring.mouse_entered.connect(func() -> void: entry.hover = true)
	ring.mouse_exited.connect(func() -> void:
		entry.hover = false
		entry.left = RING_SECONDS)
	ring.draw.connect(_paint.bind(ring, entry))
	_row.add_child(ring)
	return entry

func _refresh(skill: String) -> void:
	var entry: Dictionary = _rings[skill]
	var known: Dictionary = _known.get(skill, {})
	entry.progress = 0.0
	entry.level.text = ""
	if not known.is_empty():
		entry.level.text = str(known.level)
		entry.progress = 1.0
		if known.next > 0:
			entry.progress = clampf(float(known.xp - known.floor) / float(known.next - known.floor), 0.0, 1.0)
	var tip: Variant = tips.call(skill) if tips.is_valid() else null
	entry.ring.tooltip_text = tip if tip is String and not tip.is_empty() else skill
	entry.ring.queue_redraw()

func _paint(on: Control, entry: Dictionary) -> void:
	var middle := on.size / 2.0
	var radius := minf(on.size.x, on.size.y) / 2.0 - RING_WIDTH
	on.draw_circle(middle, radius + RING_WIDTH / 2.0, Color(0.0, 0.0, 0.0, 0.55))
	on.draw_arc(middle, radius, 0.0, TAU, 48, Color(1.0, 1.0, 1.0, 0.18), RING_WIDTH, true)
	if entry.progress > 0.0:
		on.draw_arc(middle, radius, -PI / 2.0, -PI / 2.0 + TAU * entry.progress, 48, UiTheme.AMBER, RING_WIDTH, true)

func _process(delta: float) -> void:
	for skill: String in _rings.keys():
		var entry: Dictionary = _rings[skill]
		if entry.hover:
			entry.left = RING_SECONDS
			entry.ring.modulate.a = 1.0
			continue
		entry.left -= delta
		if entry.left <= 0.0:
			entry.ring.queue_free()
			_rings.erase(skill)
		elif entry.left < FADE:
			entry.ring.modulate.a = entry.left / FADE
	if _rings.is_empty():
		set_process(false)

## A level was gained: the skill's ring, if it is up, swells once.
func pulse(skill: String) -> void:
	if not _rings.has(skill) or Accessibility.reduced_motion:
		return
	var ring: Control = _rings[skill].ring
	ring.pivot_offset = ring.size / 2.0
	var tween := ring.create_tween()
	tween.tween_property(ring, "scale", Vector2.ONE * 1.3, 0.15).set_ease(Tween.EASE_OUT)
	tween.tween_property(ring, "scale", Vector2.ONE, 0.3).set_ease(Tween.EASE_IN_OUT)

## What is showing now, as "Skill +total" (the total gained while the ring has stayed up).
func texts() -> Array:
	return _rings.keys().map(func(k: String) -> String: return "%s +%d" % [k, _rings[k].total])

## The ring for `skill`: its level text and how full it is, for tests.
func ring_of(skill: String) -> Dictionary:
	if not _rings.has(skill):
		return {}
	return {"level": _rings[skill].level.text, "progress": _rings[skill].progress, "tip": _rings[skill].ring.tooltip_text}

func _glide(ring: Control, amount: int) -> void:
	if not is_instance_valid(ring) or ring.is_queued_for_deletion():
		return
	var label := Label.new()
	label.text = "+%d xp" % amount
	label.mouse_filter = Control.MOUSE_FILTER_IGNORE
	label.add_theme_font_size_override("font_size", FONT_SIZE)
	label.add_theme_color_override("font_color", UiTheme.TEXT)
	label.add_theme_color_override("font_outline_color", UiTheme.OUTLINE)
	label.add_theme_constant_override("outline_size", 4)
	add_child(label)
	var rect := ring.get_global_rect()
	var at := Vector2(rect.get_center().x - label.get_minimum_size().x / 2.0, rect.end.y + GLIDE_GAP + GLIDE_RISE)
	# A few gains at once start at different heights so they can be read.
	at.y += (_gliding % 3) * 20.0
	_gliding += 1
	label.position = at
	var tween := label.create_tween()
	if not Accessibility.reduced_motion:
		tween.tween_property(label, "position:y", at.y - GLIDE_RISE, GLIDE).set_ease(Tween.EASE_OUT)
	tween.parallel().tween_property(label, "modulate:a", 0.0, GLIDE * 0.4).set_delay(GLIDE * 0.6)
	tween.tween_callback(label.queue_free)

## Gains still floating.
func gliding() -> int:
	return get_children().filter(func(n: Node) -> bool: return n is Label and not n.is_queued_for_deletion()).size()
