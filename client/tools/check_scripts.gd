extends SceneTree
## Loads every GDScript in the project and fails on the first that does not compile, in about a second.
## Run: godot --headless --path client -s res://tools/check_scripts.gd  (prints SCRIPTS_OK or SCRIPTS_FAIL)

func _init() -> void:
	var bad := []
	var count := 0
	for path in _scripts("res://"):
		count += 1
		var script := load(path) as GDScript
		if script == null or not script.can_instantiate():
			bad.append(path)
	if bad.is_empty():
		print("SCRIPTS_OK:%d" % count)
		quit(0)
	else:
		print("SCRIPTS_FAIL:", ", ".join(bad))
		quit(1)

func _scripts(dir: String) -> Array:
	var found := []
	for name in DirAccess.get_files_at(dir):
		if name.ends_with(".gd"):
			found.append(dir.path_join(name))
	for sub in DirAccess.get_directories_at(dir):
		if not sub.begins_with(".") and sub != "addons":
			found.append_array(_scripts(dir.path_join(sub)))
	return found
