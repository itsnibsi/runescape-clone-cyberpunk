@tool
extends RefCounted
## Opens a file in the external editor chosen in Editor Settings (`jig/external_editor`), or the OS default.

const Model := preload("res://addons/jig/diagnostics_model.gd")
const EDITOR_SETTING := "jig/external_editor"

## "" when it started, else what went wrong.
static func open_external(path: String, line: int) -> String:
	var settings := EditorInterface.get_editor_settings()
	var template: String = settings.get_setting(EDITOR_SETTING) if settings.has_setting(EDITOR_SETTING) else Model.DEFAULT_EDITOR
	var spec := Model.external_command(template, path, line, OS.get_name() == "Windows")
	if spec.is_empty():
		OS.shell_open(path)
	elif OS.create_process(spec[0], PackedStringArray(spec[1])) < 0:
		return "Could not start `%s`; change %s in Editor Settings." % [spec[0], EDITOR_SETTING]
	return ""
