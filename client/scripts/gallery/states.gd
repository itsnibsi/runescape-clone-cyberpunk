extends RefCounted
## What the gallery shows. Each state builds a real panel and then fills it with what the server would have sent, from
## the shipped content. To add one, add a line to `list`.
##
## A state is `{name, place, make}`. `place` is where the game puts it: "side" or "chat" (a movable window, with `size`),
## "middle" or "bottom". `make` returns `[panel, fill]`; `fill` is called once the panel is in the tree and returns true,
## so that a script error inside it (which returns null) is noticed.

const InventoryPanel := preload("res://scripts/ui/inventory_panel.gd")
const EquipmentPanel := preload("res://scripts/ui/equipment_panel.gd")
const SkillsPanel := preload("res://scripts/ui/skills_panel.gd")
const BankPanel := preload("res://scripts/ui/bank_panel.gd")
const ShopPanel := preload("res://scripts/ui/shop_panel.gd")
const MakePanel := preload("res://scripts/ui/make_panel.gd")
const DialoguePanel := preload("res://scripts/ui/dialogue_panel.gd")
const MessageBox := preload("res://scripts/message_box.gd")
const ChatBox := preload("res://scripts/chat_box.gd")
const UiTheme := preload("res://scripts/ui/ui_theme.gd")

## The windows' default and smallest sizes, as `world_view.gd` adds them.
const SIDE := Vector2(212, 368)
const SIDE_SMALLEST := Vector2(160, 100)
const CHAT := Vector2(460, 170)
const CHAT_SMALLEST := preload("res://scripts/world_view.gd").MESSAGES_SMALLEST

const HUGE := 2147483647
## As long as a character name may be (`shared::names`), in wide letters.
const LONG_PLAYER := "Wwwwwwwwwwwwwwww"
## Filler, not game text.
const LONG_TEXT := "This is filler that goes on for long enough to wrap several times, so that the panel has to find room for it without pushing anything off the screen or hiding the way out. "
const LONG_CHOICE := "A rather long thing to say, long enough that it has to be wrapped onto a second line of its own."
const FACE := "characters/worker.tscn"

var library: RefCounted
var conn: Node

var _ids := {}  # item key -> content id
var _all: Array = []  # every item's content id

func _init(loaded: RefCounted, stand_in: Node) -> void:
	library = loaded
	conn = stand_in
	for id: int in library.item_ids():
		_ids[library.item(id).key] = id
		_all.append(id)

func list() -> Array:
	var out := []
	for size: Array in [["", SIDE], [", smallest window", SIDE_SMALLEST]]:
		out.append(_window("Inventory: empty" + size[0], size[1], _inventory.bind([])))
		out.append(_window("Inventory: full" + size[0], size[1], _inventory.bind(_filled(28))))
		out.append(_window("Inventory: huge stacks" + size[0], size[1], _inventory.bind(_stacks(28))))
		out.append(_window("Equipment: nothing worn" + size[0], size[1], _equipment.bind([])))
		out.append(_window("Equipment: all worn" + size[0], size[1], _equipment.bind(_worn())))
		out.append(_window("Skills: level 1" + size[0], size[1], _skills.bind(1, 0, 0, 83)))
		out.append(_window("Skills: mid-level" + size[0], size[1], _skills.bind(50, 106000, 101333, 111945)))
		out.append(_window("Skills: level 99" + size[0], size[1], _skills.bind(99, 200000000, 13034431, 0)))

	out.append(_state("Bank: empty", "middle", _bank.bind([], 0)))
	out.append(_state("Bank: all slots", "middle", _bank.bind(_filled(BankPanel.BANK_SLOTS), 0)))
	out.append(_state("Bank: huge stacks", "middle", _bank.bind(_stacks(BankPanel.BANK_SLOTS), 0)))
	out.append(_state("Bank: equipment tab", "middle", _bank.bind(_filled(40), 1)))

	var purse := [_entry(0, "item.scrip", 100000)]
	var shelf := _filled(ShopPanel.SHOP_SLOTS, 10)
	var longest := _longest_item()
	var packed := purse + _filled(28).slice(1).map(func(e: Dictionary) -> Dictionary:
		return {"slot": e.slot, "item": _ids["item.rag"], "count": 1})
	out.append(_state("Shop: full shelf", "middle", _shop.bind(shelf, purse, ShopPanel.BUY, -1)))
	out.append(_state("Shop: sold out", "middle",
		_shop.bind([_entry(0, "item.hard_hat", 0)], purse, ShopPanel.BUY, 0)))
	out.append(_state("Shop: no money", "middle",
		_shop.bind([_entry(0, "item.hard_hat", 3)], [], ShopPanel.BUY, 0)))
	out.append(_state("Shop: no room", "middle",
		_shop.bind([_entry(0, "item.hard_hat", 3)], packed, ShopPanel.BUY, 0)))
	out.append(_state("Shop: selling", "middle",
		_shop.bind(shelf, purse + [_entry(1, "item.burnt_fish", 1), _entry(2, "item.hard_hat", 1)], ShopPanel.SELL, 2)))
	out.append(_state("Shop: longest item name", "middle",
		_shop.bind([{"slot": 0, "item": longest, "count": HUGE}], [_entry(0, "item.scrip", HUGE)], ShopPanel.BUY, 0)))

	for station: Array in _stations():
		var everything := _all.map(func(id: int) -> Dictionary: return {"slot": 0, "item": id, "count": 99})
		out.append(_state(station[1] + ": nothing carried", "middle", _make.bind(station[0], [], 99)))
		out.append(_state(station[1] + ": everything carried", "middle", _make.bind(station[0], everything, 99)))
		out.append(_state(station[1] + ": level too low", "middle", _make.bind(station[0], everything, 1)))

	out.append(_state("Dialogue: long line", "bottom", _dialogue_line))
	out.append(_state("Dialogue: five long choices", "bottom", _dialogue_choices))

	for size: Array in [["", CHAT], [", smallest window", CHAT_SMALLEST]]:
		out.append({"name": "Messages: full log" + size[0], "place": "chat", "size": size[1], "make": _messages.bind(false)})
		out.append({"name": "Messages: long lines" + size[0], "place": "chat", "size": size[1], "make": _messages.bind(true)})
	return out

func _state(title: String, place: String, make: Callable) -> Dictionary:
	return {"name": title, "place": place, "make": make}

func _window(title: String, size: Vector2, make: Callable) -> Dictionary:
	return {"name": title, "place": "side", "size": size, "make": make}

# ---- what is carried, worn and stocked ----

func _entry(slot: int, key: String, count: int) -> Dictionary:
	return {"slot": slot, "item": _ids[key], "count": count}

## `slots` filled, going round the items again when they run out.
func _filled(slots: int, count := 1) -> Array:
	return range(slots).map(func(slot: int) -> Dictionary:
		return {"slot": slot, "item": _all[slot % _all.size()], "count": count})

## The same, with counts on both sides of each way of shortening them.
func _stacks(slots: int) -> Array:
	var counts := [99999, 100000, 9999999, 10000000, HUGE]
	return range(slots).map(func(slot: int) -> Dictionary:
		return {"slot": slot, "item": _all[slot % _all.size()], "count": counts[slot % counts.size()]})

## One thing in every gear slot that content can fill.
func _worn() -> Array:
	var by_slot := {}
	for id: int in _all:
		var slot: int = library.item(id).wear_slot
		if slot >= 0:
			by_slot[slot] = {"slot": slot, "item": id, "count": 1}
	return by_slot.values()

func _longest_item() -> int:
	var longest: int = _all[0]
	for id: int in _all:
		if library.item(id).name.length() > library.item(longest).name.length():
			longest = id
	return longest

func _shop_id() -> int:
	for id in range(1, 1000):
		if not library.shop(id).is_empty():
			return id
	return 0

## `[content id, name]` of every object that makes something.
func _stations() -> Array:
	var out := []
	for key: String in library.object_keys():
		var object: Dictionary = library.object(key)
		if not library.recipes(object.id).is_empty():
			out.append([object.id, object.name])
	return out

# ---- the panels ----

func _inventory(items: Array) -> Array:
	var panel := InventoryPanel.new()
	panel.library = library
	panel.moved.connect(conn.move_item)
	return [panel, func() -> bool:
		panel.show_items(items)
		return true]

func _equipment(items: Array) -> Array:
	var panel := EquipmentPanel.new()
	panel.library = library
	return [panel, func() -> bool:
		panel.show_items(items)
		return true]

func _skills(level: int, xp: int, floor_xp: int, next: int) -> Array:
	var panel := SkillsPanel.new()
	return [panel, func() -> bool:
		var skills: Array = ClassDB.class_call_static("GameConnection", "untrained_skills")
		for skill: Dictionary in skills:
			skill.merge({"level": level, "xp": xp, "floor": floor_xp, "next": next}, true)
		panel.show_skills(skills)
		return true]

func _bank(items: Array, tab: int) -> Array:
	var panel := BankPanel.new(library)
	panel.conn = conn
	return [panel, func() -> bool:
		panel.carried.show_items(_filled(28))
		panel.gear.show_items(_worn())
		panel.open(items)
		panel.show_tab(tab)
		return true]

## `picked` is the slot chosen on the shown tab, or -1.
func _shop(shelf: Array, carried: Array, tab: int, picked: int) -> Array:
	var panel := ShopPanel.new(library)
	panel.conn = conn
	return [panel, func() -> bool:
		panel.open(_shop_id(), shelf)
		panel.show_carried(carried)
		panel.show_tab(tab)
		if picked >= 0:
			panel.select(picked)
		return true]

func _make(station: int, carried: Array, level: int) -> Array:
	var panel := MakePanel.new(library)
	panel.conn = conn
	return [panel, func() -> bool:
		var levels := {}
		for recipe: Dictionary in library.recipes(station):
			levels[recipe.skill] = level
		panel.show_levels(levels)
		panel.show_carried(carried)
		panel.open(station)
		return true]

func _dialogue() -> DialoguePanel:
	var panel := DialoguePanel.new()
	panel.continued.connect(func(seq: int) -> void: print("[gallery] would continue %d" % seq))
	panel.chose.connect(func(seq: int, option: int) -> void: print("[gallery] would choose %d of %d" % [option, seq]))
	panel.dismissed.connect(func() -> void: print("[gallery] would close the dialogue"))
	return panel

func _dialogue_line() -> Array:
	var panel := _dialogue()
	return [panel, func() -> bool:
		panel.show_line(LONG_PLAYER, FACE, 1, LONG_TEXT.repeat(2))
		return true]

func _dialogue_choices() -> Array:
	var panel := _dialogue()
	return [panel, func() -> bool:
		panel.show_choices(LONG_PLAYER, FACE, 1,
			PackedStringArray([LONG_CHOICE, LONG_CHOICE, LONG_CHOICE, LONG_CHOICE, LONG_CHOICE]))
		return true]

func _messages(long: bool) -> Array:
	var messages := MessageBox.new()
	var panel := ChatBox.new(messages)
	return [panel, func() -> bool:
		if long:
			messages.add_line(LONG_TEXT.repeat(3).left(panel.max_chars), LONG_PLAYER)
			messages.add_line("a".repeat(panel.max_chars), LONG_PLAYER)
			messages.add_line(LONG_TEXT)
		else:
			for i in MessageBox.KEPT:
				if i % 3 == 0:
					messages.add_line("Game message %d." % (i + 1))
				else:
					messages.add_line("Line %d." % (i + 1), LONG_PLAYER if i % 3 == 1 else "Al",
						UiTheme.CHAT_PLAYER)
		return true]
