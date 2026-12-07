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
	print("LOGIN_OK")
	get_tree().quit(0)

func _fail(reason: String) -> void:
	print("LOGIN_FAIL:", reason)
	get_tree().quit(1)
