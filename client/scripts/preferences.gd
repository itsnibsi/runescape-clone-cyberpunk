extends RefCounted
## What this computer remembers of how the game is set up, as `section/name` values in one file. These are not part of
## the character: they stay with the machine. With no path nothing is read or written (smoke tests, screenshots).

const DEFAULT_PATH := "user://settings.cfg"

var _path: String
var _file := ConfigFile.new()

func _init(path := DEFAULT_PATH) -> void:
	_path = path
	if not _path.is_empty():
		_file.load(_path)  # a missing or broken file leaves the defaults

func read(section: String, name: String, fallback: Variant) -> Variant:
	var value: Variant = _file.get_value(section, name, fallback)
	return value if typeof(value) == typeof(fallback) else fallback

func write(section: String, name: String, value: Variant) -> void:
	_file.set_value(section, name, value)
	if not _path.is_empty():
		_file.save(_path)
