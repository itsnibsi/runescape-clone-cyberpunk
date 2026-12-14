extends Node
## `studio godot gallery --sheet <png>`, run windowed (a headless Godot draws nothing): saves the contact sheet of every
## gallery state, then prints `GALLERY_SHEET_OK` or `GALLERY_SHEET_FAIL:<reason>`.

func run(args: PackedStringArray) -> void:
	var path := ""
	for arg in args:
		if arg.begins_with("--gallery-sheet="):
			path = arg.substr("--gallery-sheet=".length())
	var gallery: Control = load("res://gallery.tscn").instantiate()
	add_child(gallery)
	await get_tree().process_frame
	if gallery.states.is_empty():
		return _finish("no states", false)
	DirAccess.make_dir_recursive_absolute(path.get_base_dir())
	var ok: bool = await gallery.export_sheet(path)
	if not ok:
		var why := "could not save %s" % path if gallery.sheet_broken.is_empty() else "did not build: %s" % ", ".join(gallery.sheet_broken)
		return _finish(why, false)
	_finish(path, true)

func _finish(what: String, ok: bool) -> void:
	print(("GALLERY_SHEET_OK:" if ok else "GALLERY_SHEET_FAIL:") + what)
	get_tree().quit(0 if ok else 1)
