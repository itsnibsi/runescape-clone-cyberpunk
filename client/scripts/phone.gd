extends RefCounted
## What differs in the Android package (`tools/android/build.py`): the game data is unpacked from the package, because
## the server reads real files, and the interface starts large enough for a finger.

const CONTENT_ZIP := "res://content.zip"
const CONTENT_DIR := "user://content"
const UNPACKING := "user://content.zip"
## The interface is laid out for at least this many lines (`MIN_WINDOW` in `main.gd` is 640).
const LINES := 680.0

static func packaged() -> bool:
	return OS.get_name() == "Android"

static func touch() -> bool:
	return OS.has_feature("mobile")

## Percent, for the window's size in pixels.
static func interface_scale(window: Vector2i) -> int:
	return clampi(roundi(window.y / LINES * 20.0) * 5, 100, 200) if touch() else 100

## The unpacked game data. Unpacked again whenever the package carries other data than was unpacked last.
static func content_dir() -> String:
	var folder := ProjectSettings.globalize_path(CONTENT_DIR)
	# Read once, start to end. The package compresses the zip again, so every seek in it there unpacks it from the start:
	# opening it in place took most of a minute on a fast computer.
	var packed := FileAccess.get_file_as_bytes(CONTENT_ZIP)
	var hashing := HashingContext.new()
	hashing.start(HashingContext.HASH_MD5)
	hashing.update(packed)
	var stamp := hashing.finish().hex_encode()
	var stamp_file := CONTENT_DIR + ".md5"
	if FileAccess.file_exists(stamp_file) and FileAccess.get_file_as_string(stamp_file) == stamp:
		return folder
	_clear(CONTENT_DIR)
	var copy := FileAccess.open(UNPACKING, FileAccess.WRITE)
	if copy == null or not copy.store_buffer(packed):
		push_error("The packaged game data could not be copied out")
		return folder
	copy.close()
	var zip := ZIPReader.new()
	var error := zip.open(UNPACKING)
	if error != OK:
		push_error("The packaged game data cannot be read: %s" % error_string(error))
		return folder
	for path in zip.get_files():
		if path.ends_with("/"):
			continue
		var target := CONTENT_DIR.path_join(path)
		DirAccess.make_dir_recursive_absolute(target.get_base_dir())
		var file := FileAccess.open(target, FileAccess.WRITE)
		if file == null or not file.store_buffer(zip.read_file(path)):
			push_error("The game data could not be unpacked: %s" % target)
			return folder  # without the stamp, so the next start tries again
	zip.close()
	DirAccess.remove_absolute(UNPACKING)
	var done := FileAccess.open(stamp_file, FileAccess.WRITE)
	if done != null:
		done.store_string(stamp)
	return folder

static func _clear(folder: String) -> void:
	if not DirAccess.dir_exists_absolute(folder):
		return
	for file in DirAccess.get_files_at(folder):
		DirAccess.remove_absolute(folder.path_join(file))
	for inner in DirAccess.get_directories_at(folder):
		_clear(folder.path_join(inner))
	DirAccess.remove_absolute(folder)
