extends Control
## What a fight needs read at a glance: who you are fighting and how they stand, what is true of you, and a warning at
## the edges of the screen when you are badly hurt. It only shows what it is told.
##
## The enemy strip floats over the fought creature's head: its name, level, a bar with the number inside, and a second
## row for effects only while there are any. It goes the moment the target is gone or the fight has gone quiet.

const UiTheme := preload("res://scripts/ui/ui_theme.gd")
const EffectIcons := preload("res://scripts/ui/effect_icons.gd")

const WIDTH := 200.0
const BAR := 16.0
## There is no "fight over" message from the server. Every swing, hit or miss, is an event, and the slowest swing is a
## few beats apart, so a target nothing has happened with for this long is no longer being fought.
const QUIET_SECONDS := 4.0
## Health at or under this share is badly hurt.
const LOW := 0.25

## The entity being fought, or -1.
var target := -1

var _strip := PanelContainer.new()
var _name := Label.new()
var _level := Label.new()
var _bar := Control.new()
var _bar_label := Label.new()
var _effects := Label.new()
## The icons for what is true of us.
var own := EffectIcons.new()
var _edge := Panel.new()
var _quiet := 0.0
var _fill := 1.0
var _clock := 0.0
var _bar_text := ""
var _text := ""

func _init() -> void:
	theme = UiTheme.theme()
	set_anchors_preset(Control.PRESET_FULL_RECT)
	mouse_filter = Control.MOUSE_FILTER_IGNORE

	# A red rim, soft inwards, behind everything else here.
	var rim := StyleBoxFlat.new()
	rim.draw_center = false
	rim.border_color = Color(0.75, 0.08, 0.05, 0.5)
	rim.set_border_width_all(18)
	rim.border_blend = true
	_edge.add_theme_stylebox_override(&"panel", rim)
	_edge.set_anchors_preset(Control.PRESET_FULL_RECT)
	_edge.mouse_filter = Control.MOUSE_FILTER_IGNORE
	_edge.visible = false
	add_child(_edge)

	_strip.theme_type_variation = &"Notice"
	_strip.custom_minimum_size.x = WIDTH
	_strip.mouse_filter = Control.MOUSE_FILTER_IGNORE
	var rows := VBoxContainer.new()
	rows.add_theme_constant_override(&"separation", UiTheme.TIGHT)
	rows.mouse_filter = Control.MOUSE_FILTER_IGNORE
	var top := HBoxContainer.new()
	top.add_theme_constant_override(&"separation", UiTheme.GAP)
	top.mouse_filter = Control.MOUSE_FILTER_IGNORE
	_name.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	_name.clip_text = true
	_name.text_overrun_behavior = TextServer.OVERRUN_TRIM_ELLIPSIS
	_name.mouse_filter = Control.MOUSE_FILTER_IGNORE
	_level.theme_type_variation = &"Note"
	_level.add_theme_color_override(&"font_color", UiTheme.AMBER)
	_level.mouse_filter = Control.MOUSE_FILTER_IGNORE
	for part: Control in [_name, _level]:
		top.add_child(part)
	_bar.custom_minimum_size = Vector2(0.0, BAR)
	_bar.mouse_filter = Control.MOUSE_FILTER_IGNORE
	_bar.draw.connect(_paint)
	_bar_label.theme_type_variation = &"Note"
	_bar_label.add_theme_color_override(&"font_color", UiTheme.TEXT)
	_bar_label.set_anchors_preset(Control.PRESET_FULL_RECT)
	_bar_label.horizontal_alignment = HORIZONTAL_ALIGNMENT_CENTER
	_bar_label.vertical_alignment = VERTICAL_ALIGNMENT_CENTER
	_bar_label.mouse_filter = Control.MOUSE_FILTER_IGNORE
	_bar.add_child(_bar_label)
	_effects.theme_type_variation = &"Note"
	_effects.add_theme_color_override(&"font_color", UiTheme.AMBER)
	_effects.mouse_filter = Control.MOUSE_FILTER_IGNORE
	for part: Control in [top, _bar, _effects]:
		rows.add_child(part)
	_strip.add_child(rows)
	_strip.visible = false
	add_child(_strip)
	add_child(own)

var kept := false

## Something happened between us and `id`: it is the target from now.
func engage(id: int) -> void:
	kept = kept and target == id
	target = id
	_quiet = 0.0

## The player picked `id` out: it stays the target until it is gone or another is.
func choose(id: int) -> void:
	engage(id)
	kept = true

func forget() -> void:
	target = -1
	kept = false
	_strip.visible = false

## Each frame. `shown` is the target's `{name, level, current, max, effects}`, or empty if it is gone; health is -1
## until the server has said it, which it does only once the creature is hurt, so until then the bar is full with no
## number. The strip stands over `head`, a screen point at the top of the target, and goes at once when the target is
## gone or the fight has gone quiet.
func show_target(shown: Dictionary, head: Vector2, delta: float) -> void:
	_quiet += delta
	if target < 0 or shown.is_empty() or (_quiet > QUIET_SECONDS and not kept):
		forget()
		return
	_strip.visible = true
	_name.text = shown.name
	_level.text = "" if shown.level <= 0 else "Lv %d" % shown.level
	_level.visible = shown.level > 0
	var known: bool = shown.max > 0
	_bar_text = "%d/%d" % [shown.current, shown.max] if known else ""
	_fill = clampf(float(shown.current) / float(shown.max), 0.0, 1.0) if known else 1.0
	_bar_label.text = _bar_text
	_bar.queue_redraw()
	_effects.text = shown.effects
	_effects.visible = not shown.effects.is_empty()
	_text = " ".join([shown.name if shown.level <= 0 else "%s (level-%d)" % [shown.name, shown.level],
		_bar_text, shown.effects]).strip_edges()
	_strip.reset_size()
	_strip.position = _placed(head)

## Where the strip stands: centred over `head`, kept on screen.
func _placed(head: Vector2) -> Vector2:
	var room := get_viewport_rect().size - _strip.size
	var at := head - Vector2(_strip.size.x / 2.0, _strip.size.y + UiTheme.TIGHT)
	return Vector2(clampf(at.x, 0.0, maxf(room.x, 0.0)), clampf(at.y, 0.0, maxf(room.y, 0.0))).floor()

## What is true of us (`{word: seconds}`) as icons over the point `above`; and the rim while health is low.
func show_self(effects: Dictionary, current: int, max_health: int, above: Vector2, delta: float) -> void:
	own.show_effects(effects)
	if own.visible:
		own.position = (above - Vector2(own.size.x / 2.0, own.size.y + UiTheme.GAP)).floor()
	var hurt := is_low(current, max_health)
	_edge.visible = hurt
	if hurt:
		_clock += delta
		# A slow breath, not a flash.
		_edge.modulate.a = 0.75 + 0.25 * sin(_clock * 2.4)

static func is_low(current: int, max_health: int) -> bool:
	return max_health > 0 and current > 0 and current <= max_health * LOW

func warning() -> bool:
	return _edge.visible

## What the enemy strip says, or "".
func target_text() -> String:
	return _text if _strip.visible else ""

## The strip's rectangle on screen, or an empty one while it is not showing.
func strip_rect() -> Rect2:
	return _strip.get_global_rect() if _strip.visible else Rect2()

func _paint() -> void:
	_bar.draw_rect(Rect2(Vector2.ZERO, _bar.size), Color(0.0, 0.0, 0.0, 0.55))
	_bar.draw_rect(Rect2(Vector2.ZERO, Vector2(_bar.size.x * _fill, _bar.size.y)), Color(0.72, 0.16, 0.12))
