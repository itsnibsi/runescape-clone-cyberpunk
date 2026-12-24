extends Node
## Takes the place of `GameConnection` under the gallery's panels: each request is written to Output and nothing else
## happens.

func send_intent(what: String, args: Dictionary) -> bool:
	_say(what, [args])
	return true

func make(recipe: int, count: int) -> void:
	_say("make", [recipe, count])

func exchange_ask(item: int) -> void:
	_say("exchange_ask", [item])

func exchange_place(slot: int, buying: bool, item: int, count: int, price: int) -> void:
	_say("exchange_place", [slot, buying, item, count, price])

func exchange_cancel(slot: int) -> void:
	_say("exchange_cancel", [slot])

func exchange_collect(slot: int) -> void:
	_say("exchange_collect", [slot])

func make_close() -> void:
	_say("make_close", [])

func _say(what: String, with: Array) -> void:
	print("[gallery] would send %s %s" % [what, with])
