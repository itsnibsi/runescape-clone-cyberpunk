extends Node
## `studio godot gallery --sheet <png>`, run windowed (a headless Godot draws nothing): saves the contact sheet of every
## gallery state (`--only=shop`: of those with that in their name; `--theme=second`: in the test look), then prints `GALLERY_SHEET_OK` or `GALLERY_SHEET_FAIL:<reason>`.

const UiTheme := preload("res://scripts/ui/ui_theme.gd")
const SecondTheme := preload("res://scripts/gallery/second_theme.gd")

func run(args: PackedStringArray) -> void:
	var path := ""
	var only := ""
	for arg in args:
		if arg.begins_with("--gallery-sheet="):
			path = arg.substr("--gallery-sheet=".length())
		elif arg == "--theme=second":
			UiTheme.use(SecondTheme.files(), "second")
		elif arg.begins_with("--only="):
			only = arg.substr("--only=".length()).to_lower()
	var gallery: Control = load("res://gallery.tscn").instantiate()
	add_child(gallery)
	await get_tree().process_frame
	if gallery.states.is_empty():
		return _finish("no states", false)
	if not only.is_empty():
		var names: Array = gallery.states.map(func(s: Dictionary) -> String: return s.name.get_slice(":", 0))
		gallery.states = gallery.states.filter(func(s: Dictionary) -> bool: return s.name.to_lower().contains(only))
		if gallery.states.is_empty():
			var known := {}
			for one: String in names:
				known[one] = true
			return _finish("no state is called %s; there are %s" % [only, ", ".join(known.keys())], false)
	DirAccess.make_dir_recursive_absolute(path.get_base_dir())
	var ok: bool = await gallery.export_sheet(path)
	if not ok:
		var why := "could not save %s" % path if gallery.sheet_broken.is_empty() else "did not build: %s" % ", ".join(gallery.sheet_broken)
		return _finish(why, false)
	_finish(path, true)

func _finish(what: String, ok: bool) -> void:
	print(("GALLERY_SHEET_OK:" if ok else "GALLERY_SHEET_FAIL:") + what)
	get_tree().quit(0 if ok else 1)
