extends Control
## Minimal dev login: a character name and a Play button, until the real UI framework exists.
##
## Nothing touches the network here. The name is checked with the same rules the server uses, and a valid one is
## handed to `main.gd` through `submitted`; the world view does the connecting. The last name used is remembered in
## `user://login.cfg`.

signal submitted(character_name: String)

const RUST := Color(0.78, 0.42, 0.16)
const CONFIG_PATH := "user://login.cfg"

## Smoke tests turn this off so they never write to the user's data directory.
var remember_name := true
## Shown under the field when the screen opens (for example why the previous attempt failed).
var initial_error := ""

var _rules := NameRules.new()
var _field: LineEdit
var _error: Label
var _play: Button

func _ready() -> void:
	set_anchors_and_offsets_preset(Control.PRESET_FULL_RECT)
	var backdrop := ColorRect.new()
	backdrop.color = Color(0.10, 0.10, 0.09)
	backdrop.set_anchors_and_offsets_preset(Control.PRESET_FULL_RECT)
	add_child(backdrop)

	var centre := CenterContainer.new()
	centre.set_anchors_and_offsets_preset(Control.PRESET_FULL_RECT)
	add_child(centre)
	var panel := PanelContainer.new()
	var style := StyleBoxFlat.new()
	style.bg_color = Color(0.15, 0.13, 0.12, 0.96)
	style.border_color = RUST
	style.set_border_width_all(2)
	style.set_content_margin_all(24.0)
	panel.add_theme_stylebox_override(&"panel", style)
	centre.add_child(panel)

	var box := VBoxContainer.new()
	box.custom_minimum_size = Vector2(320.0, 0.0)
	box.add_theme_constant_override(&"separation", 12)
	panel.add_child(box)

	var title := Label.new()
	title.text = ClassDB.instantiate("Hello").display_name()
	title.add_theme_font_size_override(&"font_size", 28)
	title.add_theme_color_override(&"font_color", RUST)
	title.horizontal_alignment = HORIZONTAL_ALIGNMENT_CENTER
	box.add_child(title)

	var prompt := Label.new()
	prompt.text = "Character name"
	box.add_child(prompt)

	_field = LineEdit.new()
	_field.max_length = 40  # the rules allow 16 after trimming; leave room for stray spaces
	_field.placeholder_text = "3-16 letters, digits, spaces, _ or -"
	_field.text = _remembered_name() if remember_name else ""
	_field.text_submitted.connect(func(_t: String) -> void: _on_play())
	box.add_child(_field)

	_error = Label.new()
	_error.add_theme_color_override(&"font_color", Color(0.85, 0.35, 0.25))
	_error.autowrap_mode = TextServer.AUTOWRAP_WORD_SMART
	_error.text = initial_error
	box.add_child(_error)

	_play = Button.new()
	_play.text = "Play"
	_play.pressed.connect(_on_play)
	box.add_child(_play)

	_field.grab_focus()
	_field.select_all()

## What pressing Play (or Enter) does with `text`. Returns whether the name was accepted.
func submit_text(text: String) -> bool:
	_field.text = text
	return _on_play()

func error_text() -> String:
	return _error.text

func _on_play() -> bool:
	var problem: String = _rules.problem(_field.text)
	if not problem.is_empty():
		_error.text = problem[0].to_upper() + problem.substr(1) + "."
		_field.grab_focus()
		return false
	var normalized: String = _rules.normalized(_field.text)
	_error.text = ""
	if remember_name:
		_remember(normalized)
	submitted.emit(normalized)
	return true

func _remembered_name() -> String:
	var cfg := ConfigFile.new()
	if cfg.load(CONFIG_PATH) != OK:
		return ""
	return str(cfg.get_value("login", "name", ""))

func _remember(character_name: String) -> void:
	var cfg := ConfigFile.new()
	cfg.set_value("login", "name", character_name)
	cfg.save(CONFIG_PATH)
