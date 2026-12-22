## Where the game data is.

const Phone := preload("res://scripts/phone.gd")

static var _path := ""

## The folder with the game data: `--content=`, else `content/` next to the Godot project.
static func path() -> String:
	if _path.is_empty():
		_path = _find()
	return _path

static func _find() -> String:
	for arg in OS.get_cmdline_user_args():
		if arg.begins_with("--content="):
			return arg.substr("--content=".length())
	if Phone.packaged():
		return Phone.content_dir()
	return ProjectSettings.globalize_path("res://").path_join("../content").simplify_path()
