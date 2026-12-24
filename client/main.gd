extends Node

const LoginScreen := preload("res://scripts/login_screen.gd")
const WorldView := preload("res://scripts/world_view.gd")
const Phone := preload("res://scripts/phone.gd")
const OldName := preload("res://scripts/old_name.gd")
const UiTheme := preload("res://scripts/ui/ui_theme.gd")

## Smoke modes must never hang a CI job: if one is still running after this long, fail loudly.
const SMOKE_WATCHDOG_S := 60.0
## The world smoke plays through every system, which takes about a minute by itself.
const WORLD_WATCHDOG_S := 240.0
## A playthrough takes as long as playing does.
const BOT_WATCHDOG_S := 880.0

## Below this the interface no longer fits.
const MIN_WINDOW := Vector2i(1024, 640)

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

func _show_login(error := "") -> void:
	var screen: Control = LoginScreen.new()
	screen.initial_error = error
	screen.submitted.connect(func(character_name: String) -> void:
		if Phone.touch():  # building the world holds the screen still for a while: say so first
			screen.show_loading()
			await get_tree().process_frame
			await get_tree().process_frame
		var remote: Dictionary = screen.remote()
		screen.queue_free()
		_enter_world(character_name, remote))
	add_child(screen)

## A certificate file to trust besides the public ones, for a server with one of its own making: `--server-ca=<pem>`.
func _authority() -> String:
	for arg in OS.get_cmdline_user_args():
		if arg.begins_with("--server-ca="):
			return arg.substr("--server-ca=".length())
	return ""

func _enter_world(character_name: String, remote := {}) -> void:
	var world: Node3D = WorldView.new()
	world.player_name = character_name
	if not remote.is_empty():
		remote.authority = _authority()
		world.remote = remote
	world.start_failed.connect(func(message: String) -> void:
		world.queue_free()
		_show_login(message))
	world.connection_lost.connect(func(message: String) -> void:
		world.queue_free()
		_show_login(message))
	world.logged_out.connect(func() -> void:
		world.queue_free()
		_show_login())
	add_child(world)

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
