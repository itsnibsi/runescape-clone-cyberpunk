@tool
extends EditorDebuggerPlugin
## The editor's end of the link to the running game (see `link_model.gd`): sends a command line, hands back the lines the
## server answered with.

const LinkModel := preload("res://addons/jig/link_model.gd")

## What the server said after command `id`.
signal answered(id: int, lines: Array)
## The game started or stopped.
signal connection_changed(connected: bool)

var _session_id := -1
var _next_id := 1

func is_connected_to_game() -> bool:
	return _session_id >= 0

## Say `text` in the game. Returns the id its answer will carry, or -1 if no game is running.
func say(text: String) -> int:
	if _session_id < 0:
		return -1
	var session := get_session(_session_id)
	if session == null or not session.is_active():
		return -1
	var id := _next_id
	_next_id += 1
	session.send_message(LinkModel.message(LinkModel.CMD_SAY), [id, text])
	return id

func _has_capture(prefix: String) -> bool:
	return prefix == LinkModel.CHANNEL

func _capture(message: String, data: Array, session_id: int) -> bool:
	if not message.begins_with(LinkModel.CHANNEL + ":"):
		return false
	match message.substr(LinkModel.CHANNEL.length() + 1):
		LinkModel.REP_READY:
			if _session_id != session_id:
				_session_id = session_id
				connection_changed.emit(true)
		LinkModel.REP_LINES:
			if data.size() == 2:
				answered.emit(int(data[0]), data[1])
	return true

func _setup_session(session_id: int) -> void:
	get_session(session_id).stopped.connect(func() -> void:
		if session_id == _session_id:
			_session_id = -1
			connection_changed.emit(false))
