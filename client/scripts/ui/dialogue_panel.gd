extends PanelContainer
## A conversation, at the bottom of the screen: the speaker's face and name, then either what they say or the choices.
## It shows what the server sent and says what was asked for by signal; `seq` goes back with each answer so that an
## old click cannot answer a newer line.

const UiTheme := preload("res://scripts/ui/ui_theme.gd")
const CloseButton := preload("res://scripts/ui/close_button.gd")
const Character := preload("res://scripts/character.gd")

const WIDTH := 520.0
const FACE := 92
const NUMBERS := [[KEY_1, KEY_KP_1], [KEY_2, KEY_KP_2], [KEY_3, KEY_KP_3], [KEY_4, KEY_KP_4], [KEY_5, KEY_KP_5]]

signal continued(seq: int)
signal chose(seq: int, option: int)
## A locked choice was tried: nothing is sent, and this says why.
signal refused(reason: String)
## The player closed it, so the server is to be told.
signal dismissed

var close_button := CloseButton.new()

var _seq := 0
var _name := Label.new()
var _line := Label.new()
var _choices := VBoxContainer.new()
var _hint := Label.new()
var _portrait := SubViewport.new()
var _person: Node3D
var _model := ""

func _init() -> void:
	theme = UiTheme.theme()
	theme_type_variation = &"BoardPanel"
	visible = false
	custom_minimum_size = Vector2(WIDTH, 0.0)
	var across := HBoxContainer.new()
	across.add_theme_constant_override(&"separation", UiTheme.PAD)
	add_child(across)
	across.add_child(_build_portrait())
	var right := VBoxContainer.new()
	right.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	right.add_theme_constant_override(&"separation", UiTheme.GAP)
	across.add_child(right)
	_name.add_theme_color_override(&"font_color", UiTheme.NAME_NPC)
	right.add_child(UiTheme.header(_name, close_button))
	_line.autowrap_mode = TextServer.AUTOWRAP_WORD_SMART
	_line.size_flags_vertical = Control.SIZE_EXPAND_FILL
	right.add_child(_line)
	right.add_child(_choices)
	_hint.text = "Click or press Space to continue"
	_hint.horizontal_alignment = HORIZONTAL_ALIGNMENT_RIGHT
	_hint.theme_type_variation = &"Note"
	right.add_child(_hint)
	close_button.pressed.connect(dismiss)

## The speaker's own model, head and shoulders, in a little world of its own.
func _build_portrait() -> Control:
	var frame := SubViewportContainer.new()
	frame.mouse_filter = Control.MOUSE_FILTER_IGNORE
	frame.size_flags_vertical = Control.SIZE_SHRINK_BEGIN
	_portrait.size = Vector2i(FACE, FACE)
	_portrait.own_world_3d = true
	_portrait.msaa_3d = Viewport.MSAA_4X
	frame.add_child(_portrait)
	var air := WorldEnvironment.new()
	air.environment = Environment.new()
	air.environment.background_mode = Environment.BG_COLOR
	air.environment.background_color = Color(0.13, 0.14, 0.15)
	air.environment.ambient_light_source = Environment.AMBIENT_SOURCE_COLOR
	air.environment.ambient_light_color = Color(0.55, 0.56, 0.60)
	_portrait.add_child(air)
	var light := DirectionalLight3D.new()
	light.rotation_degrees = Vector3(-30.0, 35.0, 0.0)
	light.light_color = Color(1.0, 0.86, 0.68)
	_portrait.add_child(light)
	var camera := Camera3D.new()
	camera.position = Vector3(0.0, 1.62, 0.95)
	camera.fov = 34.0
	_portrait.add_child(camera)
	return frame

## Put it at the bottom centre of its parent, `foot` pixels up; it grows upwards from there.
func pin(foot := 8) -> void:
	set_anchors_and_offsets_preset(Control.PRESET_CENTER_BOTTOM, Control.PRESET_MODE_MINSIZE, foot)
	grow_horizontal = Control.GROW_DIRECTION_BOTH
	grow_vertical = Control.GROW_DIRECTION_BEGIN

## Where a box of `box` goes on a `screen`: bottom centre, `foot` up, unless that would cover `taken` (the message log).
## Then it moves right of it, or, with no room there, above it.
static func spot(box: Vector2, screen: Vector2, foot: float, taken: Rect2) -> Vector2:
	var at := Vector2((screen.x - box.x) / 2.0, screen.y - foot - box.y)
	if not taken.has_area() or not Rect2(at, box).intersects(taken):
		return at
	var beside := taken.end.x + UiTheme.GAP
	if beside + box.x <= screen.x - UiTheme.GAP:
		return Vector2(beside, at.y)
	var above := taken.position.y - UiTheme.GAP - box.y
	return Vector2(at.x, above) if above >= UiTheme.GAP else at

## Keep off `taken` while it is open. Call it every frame.
func keep_clear(taken: Rect2, foot: float) -> void:
	if visible:
		position = spot(size, get_viewport_rect().size, foot, taken)

func show_line(who: String, model: String, seq: int, text: String) -> void:
	_show(who, model, seq)
	_line.text = text
	_line.visible = true
	_hint.visible = true

## `locked` is parallel to `options`: empty for a choice that can be taken, else why it cannot. A locked choice is
## shown dim with its reason beside it; the server ignores it too.
func show_choices(who: String, model: String, seq: int, options: PackedStringArray, locked := PackedStringArray()) -> void:
	_show(who, model, seq)
	for i in options.size():
		var why := locked[i] if i < locked.size() else ""
		var button := Button.new()
		button.text = "%d. %s" % [i + 1, options[i]]
		button.alignment = HORIZONTAL_ALIGNMENT_LEFT
		button.autowrap_mode = TextServer.AUTOWRAP_WORD_SMART
		button.focus_mode = Control.FOCUS_NONE
		if why.is_empty():
			button.pressed.connect(func() -> void: chose.emit(_seq, i))
		else:
			button.text += "  (%s)" % why
			for state in [&"font_color", &"font_hover_color", &"font_pressed_color"]:
				button.add_theme_color_override(state, UiTheme.DIM.darkened(0.35))
			button.tooltip_text = why
			button.set_meta(&"locked", why)
			button.pressed.connect(func() -> void: refused.emit(why))
		_choices.add_child(button)

func _show(who: String, model: String, seq: int) -> void:
	_seq = seq
	_name.text = who
	_line.text = ""
	_line.visible = false
	_hint.visible = false
	for old: Node in _choices.get_children():
		_choices.remove_child(old)
		old.queue_free()
	if model != _model:
		_model = model
		if _person != null:
			_person.queue_free()
		_person = Character.new()
		_portrait.add_child(_person)
		if not _person.setup(model):
			push_warning("no face for %s" % model)
	visible = true
	offset_top = offset_bottom  # shrink back after taller choices, from the top: the bottom edge stays put

func close() -> void:
	visible = false

func dismiss() -> void:
	close()
	dismissed.emit()

## What a pressed key asks for. Returns whether the key was used.
func key(code: Key) -> bool:
	if not visible:
		return false
	if code == KEY_SPACE and _line.visible:
		continued.emit(_seq)
		return true
	for i in _choices.get_child_count():
		if code in NUMBERS[i]:
			_choices.get_child(i).pressed.emit()
			return true
	return false

## A click on a line reads on. No click or scroll on the panel reaches the world behind it.
func _gui_input(event: InputEvent) -> void:
	if event is InputEventMouseButton:
		if event.pressed and event.button_index == MOUSE_BUTTON_LEFT and _line.visible:
			continued.emit(_seq)
		accept_event()

func speaker() -> String:
	return _name.text

func line() -> String:
	return _line.text if visible else ""

func choices() -> PackedStringArray:
	var out := PackedStringArray()
	if visible:
		for button: Button in _choices.get_children():
			out.append(button.text)
	return out

func choice_button(index: int) -> Button:
	return _choices.get_child(index)

func has_face() -> bool:
	return _person != null and _person.clip() == "Idle"
