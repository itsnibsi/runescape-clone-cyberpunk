@tool
extends EditorDebuggerPlugin
## What the game's `game_side.gd` sends: kept until the next game starts.

var lines := PackedStringArray()

func _has_capture(prefix: String) -> bool:
	return prefix == "error_copy"

func _capture(message: String, data: Array, _session_id: int) -> bool:
	if message != "error_copy:lines":
		return false
	lines.append_array(PackedStringArray(data[0]))
	return true

func _setup_session(session_id: int) -> void:
	lines = PackedStringArray()
	get_session(session_id).started.connect(func() -> void: lines = PackedStringArray())
