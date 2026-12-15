extends SceneTree
## Captures the starter templates listed in `starter_templates.json` from the exported maps (`content/maps/`) into
## `res://areas/templates/`: `godot --headless --path client -s res://addons/map_export/starters.gd`.
## Prints `STARTERS_OK:<count>` or `STARTERS_FAIL:<reason>`. Running it again rewrites the same files.

const DIR := "res://addons/map_export/"

func _initialize() -> void:
	var Catalogue: Script = load(DIR + "catalogue.gd")
	var Templates: Script = load(DIR + "palette/templates.gd")
	var wanted: Variant = JSON.parse_string(FileAccess.get_file_as_string(DIR + "starter_templates.json"))
	if not wanted is Array:
		print("STARTERS_FAIL:cannot read starter_templates.json")
		quit(1)
		return
	var library: RefCounted = Catalogue.library()
	if not library.load_squares(ProjectSettings.globalize_path("res://").path_join("../content").simplify_path()):
		print("STARTERS_FAIL:cannot read the map squares: ", library.last_error())
		quit(1)
		return
	var saved := 0
	for entry: Dictionary in wanted:
		var square: Dictionary = library.square(Vector2i(int(entry.square[0]), int(entry.square[1])), 0)
		if square.is_empty():
			print("STARTERS_FAIL:no square %s for %s" % [entry.square, entry.name])
			quit(1)
			return
		var objects: Array = square.objects.map(func(o: Dictionary) -> Dictionary:
			return {"key": o.key, "tile": Vector2i(o.x, o.y), "rot": o.rot})
		var made: Array = Templates.capture_all(objects, [entry])
		if made.is_empty() or not Templates.save(made[0]):
			print("STARTERS_FAIL:%s has no objects in its rectangle" % entry.name)
			quit(1)
			return
		saved += 1
	print("STARTERS_OK:", saved)
	quit(0)
