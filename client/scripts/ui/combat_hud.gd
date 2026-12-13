extends Control
## What a fight needs read at a glance: who you are fighting and how they stand, what is true of you, and a warning at
## the edges of the screen when you are badly hurt. It only shows what it is told.

const UiTheme := preload("res://scripts/ui/ui_theme.gd")

const WIDTH := 240.0
const BAR := 8.0
## A target nothing has happened with for this long is forgotten.
const FORGET_SECONDS := 8.0
## Health at or under this share is badly hurt.
const LOW := 0.25

## The entity being fought, or -1.
var target := -1

var _box := PanelContainer.new()
var _name := Label.new()
var _bar := Control.new()
var _health := Label.new()
var _effects := Label.new()
var _own := PanelContainer.new()
var _own_label := Label.new()
var _edge := Panel.new()
var _quiet := 0.0
var _fill := 1.0
var _clock := 0.0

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

	_box.theme_type_variation = &"Notice"
	_box.custom_minimum_size.x = WIDTH
	var rows := VBoxContainer.new()
	rows.add_theme_constant_override(&"separation", UiTheme.TIGHT)
	_bar.custom_minimum_size = Vector2(0.0, BAR)
	_bar.draw.connect(_paint)
	_effects.add_theme_color_override(&"font_color", UiTheme.AMBER)
	for part: Control in [_name, _bar, _health, _effects]:
		if part is Label:
			part.horizontal_alignment = HORIZONTAL_ALIGNMENT_CENTER
		part.mouse_filter = Control.MOUSE_FILTER_IGNORE
		rows.add_child(part)
	_health.theme_type_variation = &"Note"
	rows.mouse_filter = Control.MOUSE_FILTER_IGNORE
	_box.add_child(rows)
	_box.mouse_filter = Control.MOUSE_FILTER_IGNORE
	_box.visible = false
	add_child(_box)

	_own.theme_type_variation = &"Notice"
	_own.mouse_filter = Control.MOUSE_FILTER_IGNORE
	_own_label.add_theme_color_override(&"font_color", UiTheme.AMBER)
	_own_label.mouse_filter = Control.MOUSE_FILTER_IGNORE
	_own.add_child(_own_label)
	_own.visible = false
	add_child(_own)

## Something happened between us and `id`: it is the target from now.
func engage(id: int) -> void:
	target = id
	_quiet = 0.0

func forget() -> void:
	target = -1
	_box.visible = false

## Each frame. `shown` is the target's `{name, level, current, max, effects}`, or empty if it is gone; health is -1
## until the server has said it. The box floats over the screen point `above` (over the target's head), kept on screen.
func show_target(shown: Dictionary, above: Vector2, delta: float) -> void:
	_quiet += delta
	if target < 0 or shown.is_empty() or _quiet > FORGET_SECONDS:
		forget()
		return
	_box.visible = true
	_name.text = shown.name if shown.level <= 0 else "%s (level-%d)" % [shown.name, shown.level]
	var known: bool = shown.max > 0
	_bar.visible = known
	_health.visible = known
	if known:
		_health.text = "%d/%d" % [shown.current, shown.max]
		_fill = clampf(float(shown.current) / float(shown.max), 0.0, 1.0)
		_bar.queue_redraw()
	_effects.text = shown.effects
	_effects.visible = not shown.effects.is_empty()
	_box.reset_size()
	var room := get_viewport_rect().size - _box.size
	var at := above - Vector2(_box.size.x / 2.0, _box.size.y + UiTheme.GAP)
	_box.position = Vector2(clampf(at.x, 0.0, maxf(room.x, 0.0)), clampf(at.y, 0.0, maxf(room.y, 0.0))).floor()

## What is true of us, over the point `above`; and the rim while health is low.
func show_self(effects: String, current: int, max_health: int, above: Vector2, delta: float) -> void:
	_own.visible = not effects.is_empty()
	if _own.visible:
		_own_label.text = effects
		_own.reset_size()
		_own.position = (above - Vector2(_own.size.x / 2.0, _own.size.y + UiTheme.GAP)).floor()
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

## What the target box says, or "".
func target_text() -> String:
	return " ".join([_name.text, _health.text if _health.visible else "", _effects.text if _effects.visible else ""]) \
		.strip_edges() if _box.visible else ""

func _paint() -> void:
	_bar.draw_rect(Rect2(Vector2.ZERO, _bar.size), Color(0.0, 0.0, 0.0, 0.55))
	_bar.draw_rect(Rect2(Vector2.ZERO, Vector2(_bar.size.x * _fill, _bar.size.y)), Color(0.72, 0.16, 0.12))
