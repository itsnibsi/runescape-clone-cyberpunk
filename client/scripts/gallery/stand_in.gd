extends Node
## Takes the place of `GameConnection` under the gallery's panels: each request is written to Output and nothing else
## happens.

func deposit_all(worn: bool) -> void:
	_say("deposit_all", [worn])

func deposit(slot: int, count: int) -> void:
	_say("deposit", [slot, count])

func deposit_worn(slot: int) -> void:
	_say("deposit_worn", [slot])

func withdraw(slot: int, item: int, count: int) -> void:
	_say("withdraw", [slot, item, count])

func bank_equip(slot: int, item: int) -> void:
	_say("bank_equip", [slot, item])

func bank_move(from: int, to: int, item: int) -> void:
	_say("bank_move", [from, to, item])

func bank_close() -> void:
	_say("bank_close", [])

func move_item(from: int, to: int) -> void:
	_say("move_item", [from, to])

func buy(slot: int, item: int, count: int) -> void:
	_say("buy", [slot, item, count])

func sell(slot: int, item: int, count: int) -> void:
	_say("sell", [slot, item, count])

func shop_close() -> void:
	_say("shop_close", [])

func make(recipe: int, count: int) -> void:
	_say("make", [recipe, count])

func make_close() -> void:
	_say("make_close", [])

func _say(what: String, with: Array) -> void:
	print("[gallery] would send %s %s" % [what, with])
