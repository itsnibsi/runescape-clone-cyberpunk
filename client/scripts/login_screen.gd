extends Control
## Login: a character name, and either Play on this computer or a server's address and a password.
##
## Nothing touches the network here. The name is checked with the same rules the server uses, and a valid one is
## handed to `main.gd` through `submitted`; the world view does the connecting. The last name, and the last server, are
## remembered in `user://login.cfg`; a password never is.

signal submitted(character_name: String)
## The player stopped waiting to get into a server.
signal called_off

const UiTheme := preload("res://scripts/ui/ui_theme.gd")
const CONFIG_PATH := "user://login.cfg"

## Where the name and the tick are kept; smoke tests point this elsewhere.
var config_path := CONFIG_PATH
## Ticked to go straight in the next time the game starts.
var auto_box := CheckBox.new()

## Smoke tests turn this off so they never write to the user's data directory.
var remember_name := true
## Shown under the field when the screen opens (for example why the previous attempt failed).
var initial_error := ""

var _rules := NameRules.new()
var _field: LineEdit
var _error: Label
var _play: Button
## While signing in to a server: what is happening, and the way out of it.
var status := Label.new()
var cancel: Button
var _waiting := false
## Off: this computer, by name alone.
var online_box := CheckBox.new()
var server_field := LineEdit.new()
var password_field := LineEdit.new()
var create_box := CheckBox.new()

const DEFAULT_PORT := 43600
const ActionButton := preload("res://scripts/ui/widgets/action_button.gd")

func _ready() -> void:
	theme = UiTheme.theme()
	set_anchors_and_offsets_preset(Control.PRESET_FULL_RECT)
	var backdrop := ColorRect.new()
	backdrop.color = Color(0.055, 0.060, 0.068)
	backdrop.set_anchors_and_offsets_preset(Control.PRESET_FULL_RECT)
	add_child(backdrop)

	var centre := CenterContainer.new()
	centre.set_anchors_and_offsets_preset(Control.PRESET_FULL_RECT)
	add_child(centre)
	var panel := PanelContainer.new()
	panel.theme_type_variation = &"ScreenPanel"
	centre.add_child(panel)

	var box := VBoxContainer.new()
	box.custom_minimum_size = Vector2(320.0, 0.0)
	box.add_theme_constant_override(&"separation", 12)
	panel.add_child(box)

	var title := Label.new()
	title.text = ClassDB.instantiate("Hello").display_name()
	title.add_theme_font_size_override(&"font_size", 28)
	title.add_theme_color_override(&"font_color", UiTheme.AMBER)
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

	online_box.text = "Join a server"
	online_box.focus_mode = Control.FOCUS_NONE
	online_box.toggled.connect(func(_on: bool) -> void: _show_fields())
	box.add_child(online_box)
	server_field.placeholder_text = "Server address, like play.example.org"
	server_field.text = str(_config(config_path).get_value("login", "server", "")) if remember_name else ""
	box.add_child(server_field)
	password_field.placeholder_text = "Password"
	password_field.secret = true
	password_field.text_submitted.connect(func(_t: String) -> void: _on_play())
	box.add_child(password_field)
	create_box.text = "Make a new account"
	create_box.focus_mode = Control.FOCUS_NONE
	box.add_child(create_box)

	_error = Label.new()
	_error.add_theme_color_override(&"font_color", Color(0.85, 0.35, 0.25))
	_error.autowrap_mode = TextServer.AUTOWRAP_WORD_SMART
	_error.text = initial_error
	box.add_child(_error)

	auto_box.text = "Log in automatically"
	auto_box.focus_mode = Control.FOCUS_NONE
	auto_box.button_pressed = remember_name and bool(_config(config_path).get_value("login", "auto", false))
	auto_box.toggled.connect(func(_on: bool) -> void:
		if remember_name:
			_save("auto", auto_box.button_pressed))
	box.add_child(auto_box)

	_play = Button.new()
	_play.text = "Play"
	_play.pressed.connect(_on_play)
	box.add_child(_play)

	status.autowrap_mode = TextServer.AUTOWRAP_WORD_SMART
	status.horizontal_alignment = HORIZONTAL_ALIGNMENT_CENTER
	status.visible = false
	box.add_child(status)
	cancel = ActionButton.make("Cancel", func() -> void:
		_wait("")
		called_off.emit())
	cancel.visible = false
	box.add_child(cancel)

	online_box.button_pressed = remember_name and bool(_config(config_path).get_value("login", "online", false))
	_show_fields()
	_field.grab_focus()
	_field.select_all()

func _show_fields() -> void:
	for part: Control in [server_field, password_field, create_box]:
		part.visible = online_box.button_pressed
	auto_box.visible = not online_box.button_pressed  # a password is never kept, so there is nothing to go in with

## `{host, port, password, create}` of the server to join, `{}` for this computer. Call it once a name was accepted.
func remote() -> Dictionary:
	if not online_box.button_pressed:
		return {}
	var where := address(server_field.text)
	return {"host": where[0], "port": where[1], "password": password_field.text, "create": create_box.button_pressed}

## `[host, port]` from `host`, `host:port` or `[ipv6]:port`; an empty host if it makes no sense.
static func address(text: String) -> Array:
	var host := text.strip_edges()
	var port := DEFAULT_PORT
	var colon := host.rfind(":")
	if host.begins_with("["):
		var end := host.find("]")
		if end < 0:
			return ["", 0]
		colon = end + 1 if host.substr(end + 1).begins_with(":") else -1
	elif host.count(":") > 1:
		colon = -1  # an IPv6 address by itself
	if colon >= 0:
		var number := host.substr(colon + 1)
		if not number.is_valid_int() or int(number) < 1 or int(number) > 65535:
			return ["", 0]
		port = int(number)
		host = host.left(colon)
	host = host.trim_prefix("[").trim_suffix("]")
	return ["", 0] if host.is_empty() or host.contains(" ") else [host, port]

func _problem_online() -> String:
	if address(server_field.text)[0] == "":
		return "That is not a server address."
	if password_field.text.is_empty():
		return "Type your password."
	var least: int = ClassDB.class_call_static("GameConnection", "password_min_chars")
	if create_box.button_pressed and password_field.text.length() < least:
		return "The password must have at least %d characters." % least
	return ""

## What pressing Play (or Enter) does with `text`. Returns whether the name was accepted.
func submit_text(text: String) -> bool:
	_field.text = text
	return _on_play()

func error_text() -> String:
	return _error.text

func _on_play() -> bool:
	if _waiting:
		return false
	var problem: String = _rules.problem(_field.text)
	if not problem.is_empty():
		_error.text = problem[0].to_upper() + problem.substr(1) + "."
		_field.grab_focus()
		return false
	if online_box.button_pressed:
		_error.text = _problem_online()
		if not _error.text.is_empty():
			return false
	var normalized: String = _rules.normalized(_field.text)
	_error.text = ""
	if remember_name:
		_save("name", normalized)
		_save("auto", auto_box.button_pressed and not online_box.button_pressed)
		_save("online", online_box.button_pressed)
		_save("server", server_field.text.strip_edges())
	submitted.emit(normalized)
	return true

## The name to go straight in with when the game starts, or "" to ask.
static func auto_name(path := CONFIG_PATH) -> String:
	var cfg := _config(path)
	var saved := str(cfg.get_value("login", "name", ""))
	if not bool(cfg.get_value("login", "auto", false)) or not NameRules.new().problem(saved).is_empty():
		return ""
	return saved

func _remembered_name() -> String:
	return str(_config(config_path).get_value("login", "name", ""))

## What is saved, or nothing at all if there is no file yet.
static func _config(path: String) -> ConfigFile:
	var cfg := ConfigFile.new()
	cfg.load(path)
	return cfg

func _save(key: String, value: Variant) -> void:
	var cfg := _config(config_path)
	cfg.set_value("login", key, value)
	cfg.save(config_path)

func show_loading() -> void:
	_play.text = "Loading..."
	_play.disabled = true

func forget_password() -> void:
	password_field.text = ""

func show_connecting() -> void:
	_wait("Connecting...")

## The server is full and has put us in line.
func show_place(place: int) -> void:
	_wait("The server is full. You are number %d in line." % place)
	create_box.button_pressed = false  # the account exists by now

## Signing in did not work: the form again, saying why.
func show_failed(why: String) -> void:
	_wait("")
	_error.text = why

## Show `what` in place of the Play button and hold the form still, or with "" give it back.
func _wait(what: String) -> void:
	_waiting = not what.is_empty()
	status.text = what
	status.visible = _waiting
	cancel.visible = _waiting
	_play.visible = not _waiting
	for field: LineEdit in [_field, server_field, password_field]:
		field.editable = not _waiting
	for box: CheckBox in [online_box, create_box]:
		box.disabled = _waiting
	if _waiting:
		_error.text = ""
