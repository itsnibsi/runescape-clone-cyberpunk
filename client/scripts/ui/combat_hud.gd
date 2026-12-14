extends Control
## What a fight needs read at a glance: who you are fighting and how they stand, what is true of you, and a warning at
## the edges of the screen when you are badly hurt. It only shows what it is told.
##
## The enemy strip is one small row: name, level, a bar with the number inside, and a second row for effects only while
## there are any. It can be dragged and has its own padlock (separate from the interface lock); both are remembered in
## the preferences. It goes the moment the target is gone or the fight has gone quiet.

const UiTheme := preload("res://scripts/ui/ui_theme.gd")
const EffectIcons := preload("res://scripts/ui/effect_icons.gd")
const WindowIcons := preload("res://scripts/ui/window_icons.gd")
const Preferences := preload("res://scripts/preferences.gd")

const WIDTH := 200.0
const BAR := 16.0
const PAD_SIDE := 16.0
## There is no "fight over" message from the server. Every swing, hit or miss, is an event, and the slowest swing is a
## few beats apart, so a target nothing has happened with for this long is no longer being fought.
const QUIET_SECONDS := 4.0
## Health at or under this share is badly hurt.
const LOW := 0.25
const SECTION := "enemy_strip"

## The entity being fought, or -1.
var target := -1

var _strip := PanelContainer.new()
var _name := Label.new()
var _level := Label.new()
var _padlock := Control.new()
var _bar := Control.new()
var _effects := Label.new()
## The icons for what is true of us.
var own := EffectIcons.new()
var _edge := Panel.new()
var _quiet := 0.0
var _fill := 1.0
var _clock := 0.0
var _bar_text := ""
var _text := ""
var _locked := false
var _moved := false  # dragged to a place of its own; otherwise it sits at the top middle
var _drag := false
var _prefs: Preferences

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
	_strip.mouse_filter = Control.MOUSE_FILTER_STOP
	_strip.gui_input.connect(_on_strip_input)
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
	_padlock.custom_minimum_size = Vector2(PAD_SIDE, PAD_SIDE)
	_padlock.mouse_filter = Control.MOUSE_FILTER_STOP
	_padlock.draw.connect(_paint_padlock)
	_padlock.gui_input.connect(_on_padlock_input)
	_padlock.mouse_entered.connect(_padlock.queue_redraw)
	_padlock.mouse_exited.connect(_padlock.queue_redraw)
	for part: Control in [_name, _level, _padlock]:
		top.add_child(part)
	_bar.custom_minimum_size = Vector2(0.0, BAR)
	_bar.mouse_filter = Control.MOUSE_FILTER_IGNORE
	_bar.draw.connect(_paint)
	_effects.theme_type_variation = &"Note"
	_effects.add_theme_color_override(&"font_color", UiTheme.AMBER)
	_effects.mouse_filter = Control.MOUSE_FILTER_IGNORE
	for part: Control in [top, _bar, _effects]:
		rows.add_child(part)
	_strip.add_child(rows)
	_strip.visible = false
	add_child(_strip)
	_refresh_padlock()

	add_child(own)

## Remember the strip's place and padlock in `prefs` (which may be null for nothing).
func use_preferences(prefs: Preferences) -> void:
	_prefs = prefs
	if prefs == null:
		return
	_locked = prefs.read(SECTION, "locked", false)
	if prefs.read(SECTION, "moved", false):
		_moved = true
		_strip.position = Vector2(prefs.read(SECTION, "x", 0.0), prefs.read(SECTION, "y", 0.0))
	_refresh_padlock()

## Something happened between us and `id`: it is the target from now.
func engage(id: int) -> void:
	target = id
	_quiet = 0.0

func forget() -> void:
	target = -1
	_strip.visible = false

## Each frame. `shown` is the target's `{name, level, current, max, effects}`, or empty if it is gone; health is -1
## until the server has said it. The strip goes at once when the target is gone or the fight has gone quiet.
func show_target(shown: Dictionary, delta: float) -> void:
	_quiet += delta
	if target < 0 or shown.is_empty() or _quiet > QUIET_SECONDS:
		forget()
		return
	_strip.visible = true
	_name.text = shown.name
	_level.text = "" if shown.level <= 0 else "Lv %d" % shown.level
	_level.visible = shown.level > 0
	var known: bool = shown.max > 0
	_bar.visible = known
	_bar_text = ""
	if known:
		_bar_text = "%d/%d" % [shown.current, shown.max]
		_fill = clampf(float(shown.current) / float(shown.max), 0.0, 1.0)
		_bar.queue_redraw()
	_effects.text = shown.effects
	_effects.visible = not shown.effects.is_empty()
	_text = " ".join([shown.name if shown.level <= 0 else "%s (level-%d)" % [shown.name, shown.level],
		_bar_text, shown.effects]).strip_edges()
	_strip.reset_size()
	_strip.position = _placed()

## Where the strip is: where it was dragged to, or the top middle, and always on screen.
func _placed() -> Vector2:
	var room := get_viewport_rect().size - _strip.size
	var at := _strip.position if _moved else Vector2((get_viewport_rect().size.x - _strip.size.x) / 2.0, UiTheme.PAD)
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

func is_locked() -> bool:
	return _locked

## Lock the strip where it is, or free it to be dragged.
func set_locked(on: bool) -> void:
	_locked = on
	_drag = false
	_refresh_padlock()
	if _prefs != null:
		_prefs.write(SECTION, "locked", on)

## Move the strip to `at` (a drag, or a test).
func move_strip(at: Vector2) -> void:
	if _locked:
		return
	_moved = true
	_strip.position = at
	_strip.position = _placed()
	if _prefs != null:
		_prefs.write(SECTION, "moved", true)
		_prefs.write(SECTION, "x", _strip.position.x)
		_prefs.write(SECTION, "y", _strip.position.y)

func _on_strip_input(event: InputEvent) -> void:
	if event is InputEventMouseButton and event.button_index == MOUSE_BUTTON_LEFT:
		_drag = event.pressed and not _locked
		_strip.accept_event()
	elif event is InputEventMouseMotion and _drag:
		move_strip(_strip.position + event.relative)

func _on_padlock_input(event: InputEvent) -> void:
	if event is InputEventMouseButton and event.button_index == MOUSE_BUTTON_LEFT and event.pressed:
		set_locked(not _locked)
		_padlock.accept_event()

func _refresh_padlock() -> void:
	_padlock.tooltip_text = "Unlock the enemy box (drag it anywhere)" if _locked else "Lock the enemy box where it is"
	_padlock.queue_redraw()

func _paint_padlock() -> void:
	var hot := _padlock.get_global_rect().has_point(_padlock.get_global_mouse_position())
	WindowIcons.draw(_padlock, "lock" if _locked else "unlock", Vector2.ZERO, PAD_SIDE,
		UiTheme.TEXT if _locked or hot else Color(UiTheme.DIM, 0.8))

func _paint() -> void:
	_bar.draw_rect(Rect2(Vector2.ZERO, _bar.size), Color(0.0, 0.0, 0.0, 0.55))
	_bar.draw_rect(Rect2(Vector2.ZERO, Vector2(_bar.size.x * _fill, _bar.size.y)), Color(0.72, 0.16, 0.12))
	var font: Font = UiTheme.FONT_BODY
	var size_px := UiTheme.FONT_SMALL
	var at := Vector2(0.0, (_bar.size.y + font.get_ascent(size_px) - font.get_descent(size_px)) / 2.0)
	_bar.draw_string_outline(font, at, _bar_text, HORIZONTAL_ALIGNMENT_CENTER, _bar.size.x, size_px, 4, UiTheme.OUTLINE)
	_bar.draw_string(font, at, _bar_text, HORIZONTAL_ALIGNMENT_CENTER, _bar.size.x, size_px, UiTheme.TEXT)
