extends SceneTree
## `godot --headless --path client -s res://addons/map_export/cli.gd`
## Checks the committed maps and catalogue (the maps themselves are the source: `content/maps/`). Prints `MAPS_OK`, or one
## `MAPS_FAIL:` line per problem and exits 1.

const ModelCheck := preload("res://addons/map_export/model_check.gd")
const SquareCheck := preload("res://addons/map_export/square_check.gd")

func _initialize() -> void:
	var errors := PackedStringArray()
	errors.append_array(ModelCheck.check_all())
	errors.append_array(SquareCheck.check_all())
	for error in errors:
		print("MAPS_FAIL:", error)
	if errors.is_empty():
		print("MAPS_OK")
	quit(0 if errors.is_empty() else 1)
