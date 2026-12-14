@tool
extends EditorDebuggerPlugin
## The editor's end of the debugger channel to the gallery stage: sends the tab's commands to the running stage and
## hands back what the stage reports.

const GalleryModel := preload("res://addons/jig/gallery_model.gd")

## `report` is a `GalleryModel.REP_*` name, `data` what came with it.
signal reported(report: String, data: Array)
## The stage started or stopped.
signal connection_changed(connected: bool)

var _session_id := -1

func is_connected_to_stage() -> bool:
	return _session_id >= 0

func send(command: String, data: Array = []) -> void:
	if _session_id < 0:
		return
	var session := get_session(_session_id)
	if session != null and session.is_active():
		session.send_message(GalleryModel.message(command), data)

func _has_capture(prefix: String) -> bool:
	return prefix == GalleryModel.CHANNEL

func _capture(message: String, data: Array, session_id: int) -> bool:
	if not message.begins_with(GalleryModel.CHANNEL + ":"):
		return false
	var report := message.substr(GalleryModel.CHANNEL.length() + 1)
	if report == GalleryModel.REP_STATES:
		_session_id = session_id
		connection_changed.emit(true)
	reported.emit(report, data)
	return true

func _setup_session(session_id: int) -> void:
	get_session(session_id).stopped.connect(func() -> void:
		if session_id == _session_id:
			_session_id = -1
			connection_changed.emit(false))
