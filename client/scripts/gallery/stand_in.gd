extends Node
## Takes the place of `GameConnection` under the gallery's panels: each request is written to Output and nothing else
## happens.

func send_intent(what: String, args: Dictionary) -> bool:
	_say(what, [args])
	return true

func make(recipe: int, count: int) -> void:
	_say("make", [recipe, count])

func make_close() -> void:
	_say("make_close", [])

func _say(what: String, with: Array) -> void:
	print("[gallery] would send %s %s" % [what, with])
