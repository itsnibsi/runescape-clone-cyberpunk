extends Node
## The game's half of the Jig link (an autoload; see `link_model.gd`). The editor sends a command line over the debugger
## channel; this hands it to the world view as chat and sends back what the server says in the next moments. Does nothing
## outside the editor's debugger, and nothing in a build that is not a debug build.

const LinkModel := preload("res://addons/jig/link_model.gd")

## A command to say as chat.
signal say_requested(text: String)

var _exchange := LinkModel.Exchange.new()

func _ready() -> void:
	if not EngineDebugger.is_active() or not OS.is_debug_build():
		set_process(false)
		return
	EngineDebugger.register_message_capture(LinkModel.CHANNEL, _on_message)
	_announce()

## Said again every few seconds, so that an editor panel that came up later, or missed it, still finds the game.
func _announce() -> void:
	EngineDebugger.send_message(LinkModel.message(LinkModel.REP_READY), [])
	get_tree().create_timer(2.0).timeout.connect(_announce)

func _on_message(message: String, data: Array) -> bool:
	if message != LinkModel.CMD_SAY or data.size() != 2:
		return false
	_exchange.ask(int(data[0]), String(data[1]), Time.get_ticks_msec())
	say_requested.emit(String(data[1]))
	return true

## The world view passes on each line the server says (a command's answer arrives as game messages).
func heard(text: String) -> void:
	_exchange.hear(text, Time.get_ticks_msec())

func _process(_delta: float) -> void:
	for answer: Dictionary in _exchange.ready(Time.get_ticks_msec()):
		EngineDebugger.send_message(LinkModel.message(LinkModel.REP_LINES), [answer.id, answer.lines])
