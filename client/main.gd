extends Node

const LoginScreen := preload("res://scripts/login_screen.gd")
const WorldView := preload("res://scripts/world_view.gd")
const Phone := preload("res://scripts/phone.gd")
const OldName := preload("res://scripts/old_name.gd")
const UiTheme := preload("res://scripts/ui/ui_theme.gd")
const LinePanel := preload("res://scripts/ui/line_panel.gd")

## Smoke modes must never hang a CI job: if one is still running after this long, fail loudly.
const SMOKE_WATCHDOG_S := 60.0
## The world smoke plays through every system, which takes about a minute by itself.
const WORLD_WATCHDOG_S := 240.0
## A playthrough takes as long as playing does.
const BOT_WATCHDOG_S := 880.0

## Below this the interface no longer fits.
const MIN_WINDOW := Vector2i(1024, 640)

## The world being played, or null at the login screen.
var world: Node3D
## The panel over the world while a dropped line is being got back.
var line_panel: CanvasLayer
## Signing in to a server from the login screen, and the screen that shows it.
var _signing: Node
var _screen: Control

func _ready() -> void:
	get_window().min_size = MIN_WINDOW
	if Phone.touch():
		get_window().content_scale_factor = Phone.interface_scale(get_window().size) / 100.0
	var args := OS.get_cmdline_user_args()
	if not UiTheme.error.is_empty():
		_show_broken(UiTheme.error, args)
		return
	if "--quit-after-net-smoke" in args:
		_run_smoke("res://scripts/net_smoke.gd", args)
		return
	if "--quit-after-world-smoke" in args:
		_run_smoke("res://scripts/world_smoke.gd", args, WORLD_WATCHDOG_S)
		return
	for arg in args:
		if arg.begins_with("--screenshot="):
			_run_smoke("res://scripts/dev_screenshot.gd", args)
			return
	for arg in args:
		if arg.begins_with("--route-profile="):
			_run_smoke("res://scripts/route_profile.gd", args, WORLD_WATCHDOG_S)
			return
	for arg in args:
		if arg.begins_with("--film="):
			_run_smoke("res://scripts/film_crew.gd", args, BOT_WATCHDOG_S)
			return
	for arg in args:
		if arg.begins_with("--play-bot="):
			_run_smoke("res://scripts/play_bot.gd", args, BOT_WATCHDOG_S)
			return
	for arg in args:
		if arg.begins_with("--editor-drive="):
			_run_smoke("res://scripts/editor/editor_drive.gd", args, WORLD_WATCHDOG_S)
			return
	if "--quit-after-editor-smoke" in args:
		_run_smoke("res://scripts/editor/editor_smoke.gd", args, WORLD_WATCHDOG_S)
		return
	if "--quit-after-ui-smoke" in args:
		_run_smoke("res://scripts/ui_smoke.gd", args)
		return
	for arg in args:
		if arg.begins_with("--gallery-sheet="):
			_run_smoke("res://scripts/gallery/gallery_sheet.gd", args)
			return
	if "--quit-after-gallery-smoke" in args:
		_run_smoke("res://scripts/gallery/gallery_smoke.gd", args)
		return
	if "--quit-after-workbench-smoke" in args:
		_run_smoke("res://scripts/workbench/workbench_smoke.gd", args)
		return
	if "--quit-after-login-smoke" in args:
		_run_smoke("res://scripts/login_smoke.gd", args)
		return
	var hello: Object = ClassDB.instantiate("Hello")
	print("EXT_OK:", hello.display_name())
	if "--quit-after-smoke" in args:
		get_tree().quit()
		return
	var brought := OldName.bring_over(OldName.old_folder(), OS.get_user_data_dir())
	if not brought.is_empty():
		print("Copied from the game's old data folder: ", ", ".join(brought))
	# Normal start: `--name=` skips the login screen (handy for a second instance or a quick test), and so does a
	# ticked "Log in automatically".
	for arg in args:
		if arg.begins_with("--name="):
			_enter_world(arg.substr("--name=".length()))
			return
	var remembered: String = LoginScreen.auto_name()
	if remembered.is_empty():
		_show_login()
	else:
		_enter_world(remembered)

## The interface files cannot be read, so there is nothing to draw the game with: say what is wrong in the engine's own
## look. A smoke run fails instead.
func _show_broken(why: String, args: PackedStringArray) -> void:
	for arg in args:
		if arg.begins_with("--quit-after-") or arg.begins_with("--screenshot=") or arg.begins_with("--gallery-sheet="):
			print("SMOKE_FAIL:interface files: ", why)
			get_tree().quit(1)
			return
	var words := Label.new()
	words.text = "The game cannot start: its interface files are broken.\n\n%s" % why
	words.autowrap_mode = TextServer.AUTOWRAP_WORD_SMART
	words.horizontal_alignment = HORIZONTAL_ALIGNMENT_CENTER
	words.vertical_alignment = VERTICAL_ALIGNMENT_CENTER
	add_child(words)
	words.set_anchors_and_offsets_preset(Control.PRESET_FULL_RECT, Control.PRESET_MODE_MINSIZE, 40)

## `remember` off keeps a test's screen away from the player's own saved name and server.
func _show_login(error := "", remember := true) -> Control:
	var screen: Control = LoginScreen.new()
	screen.remember_name = remember
	screen.initial_error = error
	screen.submitted.connect(func(character_name: String) -> void:
		var remote: Dictionary = screen.remote()
		if not remote.is_empty():
			screen.forget_password()
			sign_in(screen, character_name, remote)
			return
		if Phone.touch():  # building the world holds the screen still for a while: say so first
			screen.show_loading()
			await get_tree().process_frame
			await get_tree().process_frame
		screen.queue_free()
		_enter_world(character_name))
	screen.called_off.connect(_call_off)
	add_child(screen)
	return screen

## A certificate file to trust besides the public ones, for a server with one of its own making: `--server-ca=<pem>`.
func _authority() -> String:
	for arg in OS.get_cmdline_user_args():
		if arg.begins_with("--server-ca="):
			return arg.substr("--server-ca=".length())
	return ""

## Join the server `remote` names (`LoginScreen.remote`), with `screen` showing how it goes, and enter its world once in.
func sign_in(screen: Control, character_name: String, remote: Dictionary) -> void:
	_call_off()
	var link: Node = ClassDB.instantiate("GameConnection")
	add_child(link)  # in the tree, so that closing the window says goodbye
	var started: bool = link.begin_sign_in(remote.host, remote.port, character_name, remote.password, remote.create,
			WorldView.content_path(), remote.get("authority", _authority()))
	remote.password = ""  # not needed again, so not kept
	if not started:
		screen.show_failed(link.last_error())
		link.queue_free()
		return
	_screen = screen
	_signing = link
	_screen.set_meta("character", character_name)
	screen.show_connecting()

func _call_off() -> void:
	if _signing != null:
		_signing.shutdown()
		_signing.queue_free()
		_signing = null

func _process(_delta: float) -> void:
	if _signing == null:
		return
	var state: Dictionary = _signing.sign_in_progress()
	match state.state:
		"queued":
			_screen.show_place(state.place)
		"failed":
			_screen.show_failed(state.error)
			_call_off()
		"in":
			var link := _signing
			_signing = null
			_enter_world(_screen.get_meta("character"), link)
			link.queue_free()
			_screen.queue_free()

## Build a world. `link` is a connection already signed in to a server; without one the world starts its own server.
func _enter_world(character_name: String, link: Node = null) -> void:
	var made: Node3D = WorldView.new()
	world = made
	made.player_name = character_name
	made.link = link
	made.start_failed.connect(func(message: String) -> void:
		_leave_world()
		_show_login(message))
	made.connection_lost.connect(func(message: String) -> void:
		_leave_world()
		_show_login(message))
	made.logged_out.connect(func() -> void:
		_leave_world()
		_show_login())
	made.line_dropped.connect(_on_line_dropped)
	add_child(made)

func _leave_world() -> void:
	if line_panel != null:
		line_panel.queue_free()
		line_panel = null
	world.queue_free()
	world = null

## The world stays on screen, still, under a panel, until the line is back or given up.
func _on_line_dropped(restart: bool) -> void:
	world.process_mode = Node.PROCESS_MODE_DISABLED
	Input.mouse_mode = Input.MOUSE_MODE_VISIBLE  # it may have dropped in the middle of turning the camera
	line_panel = LinePanel.new()
	line_panel.link = world.conn
	line_panel.restart = restart
	line_panel.back.connect(_rebuild_world)
	line_panel.ended.connect(func(why: String) -> void:
		_leave_world()
		_show_login(why))
	add_child(line_panel)

## Back in: the server tells everything again, so a fresh world is built on it, with nothing left over from before. The
## panel stays up until the old world is gone.
func _rebuild_world() -> void:
	var held: Node = ClassDB.instantiate("GameConnection")
	held.take_over(world.conn)
	var character_name: String = world.player_name
	var panel := line_panel
	line_panel = null
	world.queue_free()
	await get_tree().process_frame
	_enter_world(character_name, held)
	held.free()
	panel.queue_free()

func _run_smoke(script_path: String, args: PackedStringArray, seconds := SMOKE_WATCHDOG_S) -> void:
	get_tree().create_timer(seconds).timeout.connect(func() -> void:
		print("SMOKE_FAIL:watchdog after %ss" % seconds)
		get_tree().quit(1))
	var script: Script = load(script_path)
	# A script with a parse error loads but cannot be instantiated: fail now, not at the watchdog.
	if script == null or not script.can_instantiate():
		print("SMOKE_FAIL:cannot load ", script_path)
		get_tree().quit(1)
		return
	var smoke: Node = script.new()
	add_child(smoke)
	smoke.run(args)
