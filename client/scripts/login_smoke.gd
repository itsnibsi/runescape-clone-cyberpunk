extends Node
## Headless check of the login screen, run with `-- --quit-after-login-smoke`.
## A bad name must show an error and send nothing; a good one must be handed on, normalized. Prints `LOGIN_OK` or
## `LOGIN_FAIL:<reason>`. No server is started and nothing is written to the user data directory.

func run(_args: PackedStringArray) -> void:
	var screen: Control = load("res://scripts/login_screen.gd").new()
	screen.remember_name = false
	var accepted: Array[String] = []
	screen.submitted.connect(func(n: String) -> void: accepted.append(n))
	add_child(screen)
	await get_tree().process_frame
	var panel: PanelContainer = screen.find_children("*", "PanelContainer", true, false)[0]
	if not panel.get_theme_stylebox("panel") is StyleBoxTexture:
		return _fail("the login panel does not use the interface theme")

	for bad in ["", "ab", "12345", "x".repeat(17), "Bob\n", "a'; DROP"]:
		if screen.submit_text(bad):
			return _fail("accepted %s" % [bad])
		if screen.error_text().is_empty():
			return _fail("no error shown for %s" % [bad])
	if not accepted.is_empty():
		return _fail("a bad name was submitted: %s" % [accepted])

	if not screen.submit_text("  Mara   Voss "):
		return _fail("good name refused: " + screen.error_text())
	if accepted != ["Mara Voss"]:
		return _fail("expected [Mara Voss], got %s" % [accepted])
	if not screen.error_text().is_empty():
		return _fail("error not cleared after a good name")
	screen.queue_free()

	# Logging in by itself: only when ticked, with a name the server would take, and never from the screen just shown.
	var path := OS.get_temp_dir().path_join("login_smoke.cfg")
	DirAccess.remove_absolute(path)
	var Login: Script = load("res://scripts/login_screen.gd")
	if Login.auto_name(path) != "":
		return _fail("logs in by itself with nothing saved")
	for ticked: bool in [false, true]:
		var shown: Control = Login.new()
		shown.config_path = path
		add_child(shown)
		shown.auto_box.button_pressed = ticked
		shown.submit_text("Mara Voss")
		shown.queue_free()
		var expected := "Mara Voss" if ticked else ""
		if Login.auto_name(path) != expected:
			return _fail("ticked %s, but would log in as '%s'" % [ticked, Login.auto_name(path)])
	var again: Control = Login.new()
	again.config_path = path
	var count: Array[int] = [0]
	again.submitted.connect(func(_n: String) -> void: count[0] += 1)
	add_child(again)
	await get_tree().process_frame
	if count[0] != 0 or not again.auto_box.button_pressed:
		return _fail("the screen logged in by itself, or forgot the tick")
	# Unticking is remembered at once, without having to log in.
	again.auto_box.button_pressed = false
	if Login.auto_name(path) != "":
		return _fail("unticking was not remembered")
	DirAccess.remove_absolute(path)
	print("LOGIN_OK")
	get_tree().quit(0)

func _fail(reason: String) -> void:
	print("LOGIN_FAIL:", reason)
	get_tree().quit(1)
