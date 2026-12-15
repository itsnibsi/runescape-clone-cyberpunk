extends Node
## The game's half of Error Copy (an autoload): every error and warning the engine logs (script warnings, `push_error`,
## failed calls) is sent to the editor, which keeps them for Project > Tools > Copy debugger errors. Does nothing outside
## the editor's debugger, so it costs a shipped build nothing.

const CHANNEL := "error_copy"

class Tap extends Logger:
	var lines := PackedStringArray()
	var mutex := Mutex.new()

	func _log_error(function: String, file: String, line: int, code: String, rationale: String,
			_editor_notify: bool, error_type: int, _backtraces: Array[ScriptBacktrace]) -> void:
		var kind := "WARNING" if error_type == Logger.ERROR_TYPE_WARNING else "ERROR"
		var text := rationale if not rationale.is_empty() else code
		mutex.lock()
		lines.append("%s: %s\n  at %s (%s:%d)" % [kind, text, function, file, line])
		mutex.unlock()

var _tap := Tap.new()

func _ready() -> void:
	if not EngineDebugger.is_active():
		set_process(false)
		return
	OS.add_logger(_tap)

func _exit_tree() -> void:
	if EngineDebugger.is_active():
		OS.remove_logger(_tap)

func _process(_delta: float) -> void:
	_tap.mutex.lock()
	var batch := _tap.lines
	_tap.lines = PackedStringArray()
	_tap.mutex.unlock()
	if not batch.is_empty():
		EngineDebugger.send_message(CHANNEL + ":lines", [Array(batch)])
