extends "res://scripts/ui/built_window.gd"
## The Equipment window (`content/ui/equipment.toml`): what is worn, and a tab for implants with the load carried and the
## charge left. It shows what the server sent; Dr. Lask does the fitting of implants. What the file cannot say is here: the sum
## of the load.

var gear: WornGrid:
	get:
		return parts.gear
var implants: WornGrid:
	get:
		return parts.implants
var items: Dictionary:  # gear slot -> {item, count}
	get:
		return gear.items
var charge := 100
var constitution := 10

## Takes no clicks, while the bank has its own copy open.
var locked := false:
	set(value):
		locked = value
		gear.locked = value
		implants.locked = value

func _init(library: RefCounted) -> void:
	super("equipment", library)
	needs = {"gear": "slots", "implants": "slots", "pages": "tabs"}
	# An implant only has its menu: a left click does nothing to it.
	first_say = func(node: String, _slot: int) -> bool: return node == "implants"
	rebuilt.connect(func() -> void: locked = locked)
	_show_load()
	show_charge(charge)

func show_tab(index: int) -> void:
	parts.pages.show_page(index)

## `list` is every filled gear slot, as the server sent it.
func show_items(list: Array) -> void:
	fill("equipment.slots", list)

## `list` is every fitted implant, as the server sent it.
func show_implants(list: Array) -> void:
	fill("implants.slots", list)
	_show_load()

func show_charge(percent: int) -> void:
	charge = percent
	tell("implants.charge", "Charge %d%%" % charge)

func show_constitution(level: int) -> void:
	constitution = level
	_show_load()

func _show_load() -> void:
	var carried := 0
	for slot: int in implants.items:
		carried += int(implants.info(slot).get("load", 0))
	var limit: int = _library.implant_capacity(constitution) if _library != null else 0
	tell("implants.load", "Load %d / %d" % [carried, limit])

## The item's definition, or a stand-in for one the content no longer has.
func info(slot: int) -> Dictionary:
	return gear.info(slot)

## Where a gear slot is on screen.
func slot_rect(slot: int) -> Rect2:
	return gear.slot_rect(slot)

## The gear slot at a screen point, or -1.
func slot_under(point: Vector2) -> int:
	return gear.slot_under(point)
