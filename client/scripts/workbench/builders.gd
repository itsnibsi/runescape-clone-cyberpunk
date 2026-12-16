extends Node
## Re-runs a model builder when its source is saved, so editing a Blender script or `make_world_models.gd` is enough for
## the workbench to show the result. One build at a time, off the main thread.

signal started(what: String)
## `error` is empty when the build worked.
signal finished(what: String, error: String)

const GODOT_BUILDER := "res://tools/make_world_models.gd"

var _seen := {}
var _thread: Thread
var _queue: Array[String] = []

func _ready() -> void:
	for source in _sources():
		_seen[source] = FileAccess.get_md5(source)

func _sources() -> Array[String]:
	var found: Array[String] = [ProjectSettings.globalize_path(GODOT_BUILDER)]
	var dir := _repo().path_join("tools/blender")
	for file in DirAccess.get_files_at(dir):
		if file.get_extension() == "py":
			found.append(dir.path_join(file))
	return found

static func _repo() -> String:
	return ProjectSettings.globalize_path("res://").path_join("..").simplify_path()

func poll() -> void:
	for source in _sources():
		var now := FileAccess.get_md5(source)
		if now != _seen.get(source, "") and not now.is_empty():
			_seen[source] = now
			if not source in _queue:
				_queue.append(source)
	if _thread == null and not _queue.is_empty():
		var source: String = _queue.pop_front()
		started.emit(source.get_file())
		_thread = Thread.new()
		_thread.start(_run.bind(source))

func _run(source: String) -> void:
	var command := command_for(source)
	var output: Array = []
	var code := OS.execute(command[0], command[1], output, true)
	var text := "".join(output)
	var error := ""
	if code != 0 or "SCRIPT ERROR" in text or "Traceback" in text:
		var lines := text.strip_edges().split("\n")
		error = "\n".join(lines.slice(maxi(lines.size() - 12, 0)))
		if error.is_empty():
			error = "could not run %s (exit %d)" % [command[0], code]
	_done.call_deferred(source.get_file(), error)

func _done(what: String, error: String) -> void:
	_thread.wait_to_finish()
	_thread = null
	finished.emit(what, error)

## `[program, arguments]`. A Blender script `<name>_kit.py` writes to `models/drafts/<name>/`, except the town kit.
static func command_for(source: String) -> Array:
	var client := ProjectSettings.globalize_path("res://")
	if source.get_extension() == "gd":
		return [OS.get_executable_path(), PackedStringArray(["--headless", "--path", client, "-s", GODOT_BUILDER])]
	var name := source.get_file().get_basename().trim_suffix("_kit")
	var out := client.path_join("models/town" if name == "town" else "models/drafts/" + name)
	return [_blender(), PackedStringArray(["--background", "--factory-startup", "--python-exit-code", "1", "--python", source, "--", out])]

static func _blender() -> String:
	if not OS.get_environment("BLENDER").is_empty():
		return OS.get_environment("BLENDER")
	var root := "C:/Program Files/Blender Foundation"
	var versions := DirAccess.get_directories_at(root)
	versions.sort()
	versions.reverse()
	for version in versions:
		var exe := root.path_join(version).path_join("blender.exe")
		if FileAccess.file_exists(exe):
			return exe
	return "blender"

func _exit_tree() -> void:
	if _thread != null:
		_thread.wait_to_finish()
