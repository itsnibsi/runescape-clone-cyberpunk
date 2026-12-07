extends SceneTree
## `godot --headless --path client -s res://addons/map_export/cli.gd [-- --check]`
## Prints `MAPS_OK`, or one `MAPS_FAIL:` line per problem and exits 1.

const Exporter := preload("res://addons/map_export/exporter.gd")

func _initialize() -> void:
	var errors := Exporter.export_all("--check" in OS.get_cmdline_user_args())
	for error in errors:
		print("MAPS_FAIL:", error)
	if errors.is_empty():
		print("MAPS_OK")
	quit(0 if errors.is_empty() else 1)
