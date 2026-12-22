extends RefCounted
## The game was called Rustbloom until 2026-12-22, and Godot named its data folder after it. The first normal start under
## the new name copies the save, the settings and unfinished editor work across. The old folder is only read.

const OLD_FOLDER := "app_userdata/Rustbloom"
## Copied as one: a database without its log can lack the last minutes.
const SAVE := {"rustbloom.db-wal": "last_neon.db-wal", "rustbloom.db-shm": "last_neon.db-shm", "rustbloom.db": "last_neon.db"}
const FILES := ["login.cfg", "settings.cfg", "editor_palette.json"]
const FOLDERS := ["dev", "editor_recovery"]

static func old_folder() -> String:
	var data := OS.get_data_dir()
	return data.path_join("Godot" if OS.has_feature("windows") or OS.has_feature("macos") else "godot").path_join(OLD_FOLDER)

## Copies what `to` does not have yet. Does nothing once `to` has a save. Returns the names copied.
static func bring_over(from: String, to: String) -> PackedStringArray:
	var brought := PackedStringArray()
	if not DirAccess.dir_exists_absolute(from) or FileAccess.file_exists(to.path_join("last_neon.db")):
		return brought
	for file: String in FILES:
		if _copy(from.path_join(file), to.path_join(file)):
			brought.append(file)
	for folder: String in FOLDERS:
		if not DirAccess.dir_exists_absolute(to.path_join(folder)) and _copy_folder(from.path_join(folder), to.path_join(folder)):
			brought.append(folder)
	# The save last: it is what says that this was done.
	for file: String in SAVE:
		if _copy(from.path_join(file), to.path_join(SAVE[file])):
			brought.append(SAVE[file])
	return brought

static func _copy(from: String, to: String) -> bool:
	if not FileAccess.file_exists(from) or FileAccess.file_exists(to):
		return false
	DirAccess.make_dir_recursive_absolute(to.get_base_dir())
	var error := DirAccess.copy_absolute(from, to)
	if error != OK:
		push_warning("cannot copy %s to %s: %s" % [from, to, error_string(error)])
	return error == OK

static func _copy_folder(from: String, to: String) -> bool:
	if not DirAccess.dir_exists_absolute(from):
		return false
	DirAccess.make_dir_recursive_absolute(to)
	for file in DirAccess.get_files_at(from):
		_copy(from.path_join(file), to.path_join(file))
	for folder in DirAccess.get_directories_at(from):
		_copy_folder(from.path_join(folder), to.path_join(folder))
	return true
