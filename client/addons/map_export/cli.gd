extends SceneTree
## `godot --headless --path client -s res://addons/map_export/cli.gd`
## Checks the committed maps and catalogue (the maps themselves are the source: `content/maps/`). Prints `MAPS_OK`, or one
## `MAPS_FAIL:` line per problem and exits 1.

const ModelCheck := preload("res://addons/map_export/model_check.gd")
const Catalogue := preload("res://addons/map_export/catalogue.gd")
const Models := preload("res://scripts/models.gd")
const SquareCheck := preload("res://addons/map_export/square_check.gd")

func _initialize() -> void:
	var errors := PackedStringArray()
	# Held until the end: a model nobody holds is thrown away and read from disk again at its next use (20 s, not 2).
	var held: Array[Resource] = []
	var library := Catalogue.library()
	for key: String in library.object_keys():
		var path: String = Models.DIR + library.object(key).model
		if ResourceLoader.exists(path):
			held.append(load(path))
	errors.append_array(ModelCheck.check_all())
	errors.append_array(SquareCheck.check_all())
	for error in errors:
		print("MAPS_FAIL:", error)
	if errors.is_empty():
		print("MAPS_OK")
	quit(0 if errors.is_empty() else 1)
