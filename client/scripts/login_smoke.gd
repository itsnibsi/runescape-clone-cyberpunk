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
	if not screen.remote().is_empty():
		return _fail("would join a server without being asked to")
	var wrong := _joins_a_server(screen)
	if not wrong.is_empty():
		return _fail(wrong)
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
	var carried := _brings_the_old_save()
	if not carried.is_empty():
		return _fail(carried)
	print("LOGIN_OK")
	get_tree().quit(0)

## With "Join a server" ticked: an address and a password are needed, and are handed on.
func _joins_a_server(screen: Control) -> String:
	if screen.password_field.visible:
		return "asks for a password on this computer"
	screen.online_box.button_pressed = true
	if not screen.password_field.visible or not screen.password_field.secret:
		return "no hidden password field for a server"
	for row: Array in [["", "long enough one"], ["host:x", "long enough one"], ["play.example.org", ""]]:
		screen.server_field.text = row[0]
		screen.password_field.text = row[1]
		if screen.submit_text("Mara Voss"):
			return "joined %s" % [row]
	screen.server_field.text = "play.example.org:4000"
	screen.create_box.button_pressed = true
	screen.password_field.text = "short"
	if screen.submit_text("Mara Voss"):
		return "made an account with a short password"
	screen.password_field.text = "long enough one"
	if not screen.submit_text("Mara Voss"):
		return "refused a good sign-in: " + screen.error_text()
	var wanted := {"host": "play.example.org", "port": 4000, "password": "long enough one", "create": true}
	if screen.remote() != wanted:
		return "handed on %s" % [screen.remote()]
	for row: Array in [["::1", "::1", 43600], ["[::1]:5", "::1", 5], [" a.b ", "a.b", 43600]]:
		if screen.address(row[0]) != [row[1], row[2]]:
			return "%s read as %s" % [row[0], screen.address(row[0])]
	return ""

func _fail(reason: String) -> void:
	print("LOGIN_FAIL:", reason)
	get_tree().quit(1)

## The save and settings of the game's old name come across once, and nothing already there is written over.
func _brings_the_old_save() -> String:
	var OldName: Script = load("res://scripts/old_name.gd")
	var from := OS.get_temp_dir().path_join("last_neon_old_name_from")
	var to := OS.get_temp_dir().path_join("last_neon_old_name_to")
	for folder: String in [from, to]:
		DirAccess.make_dir_recursive_absolute(folder.path_join("dev/states"))
	var old := {"rustbloom.db": "save", "rustbloom.db-wal": "log", "settings.cfg": "old settings", "editor_recovery/a/manifest.json": "work"}
	var made := {"last_neon.db": "save", "last_neon.db-wal": "log", "settings.cfg": "new settings", "editor_recovery/a/manifest.json": "work"}
	for file: String in made:
		DirAccess.remove_absolute(to.path_join(file))
	for folder: String in ["editor_recovery/a", "editor_recovery"]:
		DirAccess.remove_absolute(to.path_join(folder))
	for file: String in old:
		DirAccess.make_dir_recursive_absolute(from.path_join(file).get_base_dir())
		_write(from.path_join(file), old[file])
	_write(to.path_join("settings.cfg"), "new settings")
	OldName.bring_over(from, to)
	for file: String in made:
		if FileAccess.get_file_as_string(to.path_join(file)) != made[file]:
			return "%s was not brought over from the old name" % file
	_write(from.path_join("rustbloom.db"), "played under the old name again")
	if not OldName.bring_over(from, to).is_empty() or FileAccess.get_file_as_string(to.path_join("last_neon.db")) != "save":
		return "a save under the new name was written over by the old one"
	return ""

func _write(path: String, text: String) -> void:
	FileAccess.open(path, FileAccess.WRITE).store_string(text)
