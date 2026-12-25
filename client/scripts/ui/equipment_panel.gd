extends "res://scripts/ui/built_window.gd"
## The Equipment window (`content/ui/equipment.toml`): what is worn. It shows what the server sent.

var gear: WornGrid:
	get:
		return parts.gear
var items: Dictionary:  # gear slot -> {item, count}
	get:
		return gear.items

## Takes no clicks, while the bank has its own copy open.
var locked := false:
	set(value):
		locked = value
		gear.locked = value

func _init(library: RefCounted) -> void:
	super("equipment", library)
	needs = {"gear": "slots"}
	rebuilt.connect(func() -> void: locked = locked)

## `list` is every filled gear slot, as the server sent it.
func show_items(list: Array) -> void:
	fill("equipment.slots", list)

## The item's definition, or a stand-in for one the content no longer has.
func info(slot: int) -> Dictionary:
	return gear.info(slot)

## Where a gear slot is on screen.
func slot_rect(slot: int) -> Rect2:
	return gear.slot_rect(slot)

## The gear slot at a screen point, or -1.
func slot_under(point: Vector2) -> int:
	return gear.slot_under(point)
