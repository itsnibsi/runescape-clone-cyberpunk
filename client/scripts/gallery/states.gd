extends RefCounted
## What the gallery shows. Each state builds a real panel and then fills it with what the server would have sent, from
## the shipped content. To add one, add a line to `list`.
##
## A state is `{name, place, make}`. `place` is where the game puts it: "side" or "chat" (a movable window, with `size`),
## "middle" or "bottom". `make` returns `[panel, fill]`; `fill` is called once the panel is in the tree and returns true,
## so that a script error inside it (which returns null) is noticed.

const EquipmentPanel := preload("res://scripts/ui/equipment_panel.gd")
const SkillsPanel := preload("res://scripts/ui/skills_panel.gd")
const BankPanel := preload("res://scripts/ui/bank_panel.gd")
const ShopPanel := preload("res://scripts/ui/shop_panel.gd")
const ExchangePanel := preload("res://scripts/ui/exchange_panel.gd")
const MakePanel := preload("res://scripts/ui/make_panel.gd")
const DialoguePanel := preload("res://scripts/ui/dialogue_panel.gd")
const MessageBox := preload("res://scripts/message_box.gd")
const ChatBox := preload("res://scripts/chat_box.gd")
const UiTheme := preload("res://scripts/ui/ui_theme.gd")
const JournalPanel := preload("res://scripts/ui/journal_panel.gd")
const QuestBook := preload("res://scripts/ui/quest_book.gd")
const TrackerPanel := preload("res://scripts/ui/tracker_panel.gd")
const QuestCard := preload("res://scripts/ui/quest_card.gd")
const QuestGuide := preload("res://scripts/quest_guide.gd")
const LevelCard := preload("res://scripts/ui/level_card.gd")
const Banner := preload("res://scripts/ui/banner.gd")
const AbilityState := preload("res://scripts/ui/ability_state.gd")
const AbilityBook := preload("res://scripts/ui/ability_book.gd")
const CombatHud := preload("res://scripts/ui/combat_hud.gd")
const CharacterPanel := preload("res://scripts/ui/character_panel.gd")
const DeparturesPanel := preload("res://scripts/ui/departures_panel.gd")
const HelpPanel := preload("res://scripts/ui/help_panel.gd")
const BuiltWindow := preload("res://scripts/ui/built_window.gd")
const ContentFolder := preload("res://scripts/content_folder.gd")

## The windows' default and smallest sizes, as `world_view.gd` adds them.
const SIDE := Vector2(212, 368)
const SIDE_SMALLEST := Vector2(160, 100)
const CHAT := Vector2(460, 170)
## The tracker's own window in the default layout (`world_view.gd`).
const TRACKER := Vector2(260, 330)
## The part of the screen worth seeing on the sheet for a layer that covers the screen (`place` "screen").
const SCREEN_SIZE := Vector2i(1920, 1080)
const TOP_MIDDLE := Vector2(1920, 420)
const BOARD := Vector2(1920, 640)

const HUGE := 2147483647
## As long as a character name may be (`shared::names`), in wide letters.
const LONG_PLAYER := "Wwwwwwwwwwwwwwww"
## Filler, not game text.
const LONG_TEXT := "This is filler that goes on for long enough to wrap several times, so that the panel has to find room for it without pushing anything off the screen or hiding the way out. "
const LONG_CHOICE := "A rather long thing to say, long enough that it has to be wrapped onto a second line of its own."
const KIT := "res://scripts/gallery/kit.toml"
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
		out.append(_window("Equipment: no implants" + size[0], size[1], _implants.bind([], 100)))
		out.append(_window("Equipment: implants" + size[0], size[1], _implants.bind(_fitted(), 45)))
		out.append(_window("Skills: level 1" + size[0], size[1], _skills.bind(1, 0, 0, 83)))
		out.append(_window("Skills: mid-level" + size[0], size[1], _skills.bind(50, 106000, 101333, 111945)))
		out.append(_window("Skills: level 99" + size[0], size[1], _skills.bind(99, 200000000, 13034431, 0)))
		out.append(_window("Skills: a ladder" + size[0], size[1], _ladder))
		out.append(_window("Character: starting levels" + size[0], size[1], _character.bind(1, 0)))
		out.append(_window("Character: level 99, all worn" + size[0], size[1], _character.bind(99, 2)))
		out.append(_window("Journal: nothing started" + size[0], size[1], _journal.bind(QUEST_NEW, "")))
		out.append(_window("Journal: one in hand" + size[0], size[1], _journal.bind(QUEST_FIRST_IN_HAND, "")))
		out.append(_window("Journal: all done" + size[0], size[1], _journal.bind(QUEST_ALL_DONE, "")))
		out.append(_window("Journal: search finds nothing" + size[0], size[1], _journal.bind(QUEST_NEW, "zzzz")))
		out.append(_window("Abilities: level 1" + size[0], size[1], _abilities.bind(1)))
		out.append(_window("Abilities: level 99" + size[0], size[1], _abilities.bind(99)))

	out.append({"name": "Tracker: nothing pinned", "place": "side", "size": TRACKER, "tabs": ["tracker"],
		"make": _tracker.bind(QUEST_FIRST_IN_HAND, false)})
	out.append({"name": "Tracker: every quest pinned", "place": "side", "size": TRACKER, "tabs": ["tracker"],
		"make": _tracker.bind(QUEST_ALL_IN_HAND, true)})
	out.append(_layer("Quests: the book, one in hand", BOARD, _quest_book.bind(QUEST_FIRST_IN_HAND)))
	out.append(_layer("Quests: the book, all done", BOARD, _quest_book.bind(QUEST_ALL_DONE)))
	out.append(_layer("Quest card: finished", TOP_MIDDLE, _quest_card))
	out.append(_layer("Level card: with unlocks", TOP_MIDDLE, _level_card))
	out.append(_layer("Banner: long title and line", TOP_MIDDLE, _banner))
	out.append(_layer("Combat: target with effects, badly hurt", Vector2(SCREEN_SIZE), _combat))
	out.append(_layer("Help: every command and place", BOARD, _help))
	out.append(_state("Departures: all visited", "middle", _departures.bind(true)))
	out.append(_state("Departures: some not visited", "middle", _departures.bind(false)))

	var bank_slots: int = UiTheme.files.window("bank").nodes.stored.count
	out.append(_state("Bank: empty", "middle", _bank.bind([], 0)))
	out.append(_state("Bank: all slots", "middle", _bank.bind(_filled(bank_slots), 0)))
	out.append(_state("Bank: huge stacks", "middle", _bank.bind(_stacks(bank_slots), 0)))
	out.append(_state("Bank: equipment tab", "middle", _bank.bind(_filled(40), 1)))

	# Every building block of `content/ui`.
	out.append(_state("Kit: every widget", "middle", _kit.bind(0, false)))
	out.append(_state("Kit: a search", "middle", _kit.bind(0, true)))
	out.append(_state("Kit: the second page", "middle", _kit.bind(1, false)))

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

	var rag: int = _ids["item.rag"]
	var scrap: int = _ids["item.scrap_steel"]
	var pack := [_entry(0, "item.scrip", 2500), _entry(1, "item.scrap_steel", 1), _entry(2, "item.scrap_steel", 1)]
	var board := [
		_offer(0, true, rag, 12, 40, 40, 40, 36),
		_offer(1, false, scrap, 30, 8, 3, 0, 89),
		_offer(2, false, scrap, 45, 2, 0, 0, 0),
		_offer(4, true, longest, 2147483, 1000, 0, 0, 0),
	]
	out.append(_state("Exchange: nothing offered", "middle", _exchange.bind([], pack, "")))
	out.append(_state("Exchange: offers", "middle", _exchange.bind(board, pack, "")))
	out.append(_state("Exchange: buying", "middle", _exchange.bind([], pack, "buy")))
	out.append(_state("Exchange: a search", "middle", _exchange.bind([], pack, "search")))
	out.append(_state("Exchange: selling", "middle", _exchange.bind([], pack, "sell")))
	out.append(_state("Exchange: every slot taken", "middle",
		_exchange.bind(range(6).map(func(slot: int) -> Dictionary:
			return _offer(slot, false, scrap, 30, 8, 0, 0, 0)), pack, "sell")))

	for station: Array in _stations():
		var everything := _all.map(func(id: int) -> Dictionary: return {"slot": 0, "item": id, "count": 99})
		out.append(_state(station[1] + ": nothing carried", "middle", _make.bind(station[0], [], 99)))
		out.append(_state(station[1] + ": everything carried", "middle", _make.bind(station[0], everything, 99)))
		out.append(_state(station[1] + ": level too low", "middle", _make.bind(station[0], everything, 1)))

	out.append(_state("Dialogue: long line", "bottom", _dialogue_line))
	out.append(_state("Dialogue: five long choices", "bottom", _dialogue_choices))

	for size: Array in [["", CHAT], [", smallest window", UiTheme.files.window("messages").min]]:
		out.append({"name": "Messages: full log" + size[0], "place": "chat", "size": size[1], "make": _messages.bind(false)})
		out.append({"name": "Messages: long lines" + size[0], "place": "chat", "size": size[1], "make": _messages.bind(true)})
	return out

func _state(title: String, place: String, make: Callable) -> Dictionary:
	return {"name": title, "place": place, "make": make}

func _window(title: String, size: Vector2, make: Callable) -> Dictionary:
	return {"name": title, "place": "side", "size": size, "make": make}

## A layer over the whole screen; `crop` is how much of it the sheet shows, from the top.
func _layer(title: String, crop: Vector2, make: Callable) -> Dictionary:
	return {"name": title, "place": "screen", "size": crop, "make": make}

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

## Every implant there is, in the first places.
func _fitted() -> Array:
	var ids := _all.filter(func(id: int) -> bool: return library.item(id).get("load", 0) > 0)
	return range(mini(ids.size(), 6)).map(func(slot: int) -> Dictionary: return {"slot": slot, "item": ids[slot], "count": 1})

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

# ---- quests, from the shipped content ----

## How far along the shipped quests are: none begun, the first at its first step and the rest new, all at their first
## step, or all finished. Quests are picked by position, so new content does not break a state.
enum { QUEST_NEW, QUEST_FIRST_IN_HAND, QUEST_ALL_IN_HAND, QUEST_ALL_DONE }

## The journal as `quest_guide.gd` would give it at `progress`.
func _quests(progress: int) -> Array:
	var guide := QuestGuide.new()
	guide.quests = library.quests()
	var vars := {}
	for i in guide.quests.size():
		var quest: Dictionary = guide.quests[i]
		var value := 0
		if progress == QUEST_ALL_DONE and not quest.get("done", []).is_empty():
			value = quest.done[0].at[0]
		elif (progress == QUEST_ALL_IN_HAND or (progress == QUEST_FIRST_IN_HAND and i == 0)) and not quest.steps.is_empty():
			value = quest.steps[0].at[0]
		vars[quest.var] = value
	guide.set_vars(vars)
	var entries := guide.journal()
	guide.free()
	return entries

func _journal(progress: int, search: String) -> Array:
	var panel := JournalPanel.new()
	panel.picked.connect(func(quest: String) -> void: print("[gallery] would open the book at %s" % quest))
	return [panel, func() -> bool:
		panel.show_quests(_quests(progress))
		if not search.is_empty():
			panel.set_search(search)
		return true]

func _tracker(progress: int, pin_all: bool) -> Array:
	var panel := TrackerPanel.new()
	return [panel, func() -> bool:
		var entries := _quests(progress)
		var pins: Array = entries.map(func(e: Dictionary) -> String: return e.name) if pin_all else []
		panel.show_quests(entries, pins)
		return true]

func _quest_book(progress: int) -> Array:
	var panel := QuestBook.new()
	return [panel, func() -> bool:
		var entries := _quests(progress)
		panel.show_quests(entries)
		panel.open()
		if not entries.is_empty():
			panel.show_quest(entries[0].name)
		return true]

func _quest_card() -> Array:
	var panel := QuestCard.new()
	return [panel, func() -> bool:
		var done := _quests(QUEST_ALL_DONE).filter(func(e: Dictionary) -> bool: return e.state == "done")
		if done.is_empty():
			return false
		panel.show_quest(done[0])
		return true]

# ---- progress and fighting ----

func _level_card() -> Array:
	var panel := LevelCard.new()
	panel.unlocks = library.unlocks()
	return [panel, func() -> bool:
		if panel.unlocks.is_empty():
			return false
		var first: Dictionary = panel.unlocks[0]
		panel.announce(first.skill, first.level)
		panel.hold()
		return true]

func _banner() -> Array:
	var panel := Banner.new()
	return [panel, func() -> bool:
		panel.held = true
		panel.announce(LONG_CHOICE, LONG_TEXT)
		return true]

func _abilities(level: int) -> Array:
	var state := AbilityState.new()
	state.load_from(library)
	var panel := AbilityBook.new(state)
	return [panel, func() -> bool:
		var levels := {}
		for skill: Dictionary in ClassDB.class_call_static("GameConnection", "untrained_skills"):
			levels[skill.name] = level
		state.set_levels(levels)
		return not state.list.is_empty()]

## The enemy strip mid-screen with every effect, and our own effects and the low-health rim.
func _combat() -> Array:
	var panel := CombatHud.new()
	return [panel, func() -> bool:
		var effects := {}
		for word: String in panel.own.KNOWN:
			effects[word] = 12.0
		panel.engage(1)
		panel.show_target({"name": LONG_PLAYER, "level": 99, "current": 3, "max": 990,
			"effects": " ".join(PackedStringArray(effects.keys()))}, Vector2(SCREEN_SIZE) / 2.0, 0.0)
		panel.show_self(effects, 2, 99, Vector2(SCREEN_SIZE) / 2.0 + Vector2(0, 220), 0.0)
		return panel.warning()]

# ---- the rest ----

## `style` is the chosen combat style; at 99 everything worn counts towards the figures.
func _character(level: int, style: int) -> Array:
	var panel := CharacterPanel.new()
	return [panel, func() -> bool:
		var worn: Array = _worn().map(func(e: Dictionary) -> int: return e.item) if level >= 99 else []
		panel.show_figures(library.combat_figures(level, level, level, maxi(level, 10), level, PackedInt64Array(worn)))
		panel.show_health(level * 10, level * 10)
		panel.show_playtime(HUGE / 60)
		panel.show_style(style)
		return true]

## Every stop with a long name; `visited` false leaves every other one unknown.
func _departures(visited: bool) -> Array:
	var panel := DeparturesPanel.new()
	return [panel, func() -> bool:
		var stops := []
		for i in 6:
			stops.append({"object": i + 1, "name": "Stop %d %s" % [i + 1, LONG_PLAYER if i == 2 else ""], "distance": 40 * (i + 1),
				"x": 60 * i, "y": 20 * (i % 3), "known": visited or i % 2 == 0})
		panel.open(stops, Vector2i(150, 20), "You are here")
		return true]

func _help() -> Array:
	var panel := HelpPanel.new()
	return [panel, func() -> bool:
		panel.show_places(ClassDB.class_call_static("GameConnection", "places"))
		panel.show_commands(ClassDB.class_call_static("GameConnection", "commands"))
		panel.open()
		return true]

# ---- the panels ----

func _inventory(items: Array) -> Array:
	var panel := BuiltWindow.new("inventory", library)
	panel.conn = conn
	return [panel, func() -> bool:
		panel.fill("inventory.slots", items)
		return true]

func _equipment(items: Array) -> Array:
	var panel := EquipmentPanel.new(library)
	return [panel, func() -> bool:
		panel.show_items(items)
		return true]

func _implants(items: Array, charge: int) -> Array:
	var panel := EquipmentPanel.new(library)
	return [panel, func() -> bool:
		panel.show_items(_worn())
		panel.show_implants(items)
		panel.show_charge(charge)
		panel.show_tab(1)
		return true]

func _ladder() -> Array:
	var panel := SkillsPanel.new()
	panel.unlocks = library.unlocks()
	return [panel, func() -> bool:
		var skills: Array = ClassDB.class_call_static("GameConnection", "untrained_skills")
		for skill: Dictionary in skills:
			skill.merge({"level": 7, "xp": 700, "floor": 650, "next": 801}, true)
		panel.show_skills(skills)
		panel.open_ladder("Fabrication")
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

## The sampler `kit.toml`, which is no part of the game's content.
func _kit(tab: int, searching: bool) -> Array:
	var files: RefCounted = ClassDB.instantiate("UiFiles")
	if not files.load_with(ContentFolder.path(), "ui/kit.toml", FileAccess.get_file_as_string(KIT)):
		push_error("%s: %s" % [KIT, files.last_error()])
		return [Label.new(), func() -> bool: return false]
	var made := _filled_window(BuiltWindow.new("kit", library, files), tab)
	return [made[0], func() -> bool:
		var filled: bool = made[1].call()
		if searching:
			made[0].parts.search.text = library.item(_all[5]).name
			made[0].parts.search.text_changed.emit(made[0].parts.search.text)
		return filled]

func _filled_window(panel: BuiltWindow, tab: int) -> Array:
	panel.conn = conn
	return [panel, func() -> bool:
		panel.fill("inventory.slots", _filled(28))
		panel.fill("equipment.slots", _worn())
		panel.fill("bank.slots", _filled(40))
		for part: Control in panel.parts.values():
			if part is BuiltWindow.Pages:
				part.show_page(tab)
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

static func _offer(slot: int, buying: bool, item: int, price: int, quantity: int, traded: int, items: int,
		scrip: int) -> Dictionary:
	return {"slot": slot, "buying": buying, "item": item, "price": price, "quantity": quantity, "traded": traded,
		"items": items, "scrip": scrip, "off": false}

## `page` is what is being made on the second page: "buy", "search", "sell", or "" for the offers.
func _exchange(offers: Array, carried: Array, page: String) -> Array:
	var panel := ExchangePanel.new(library)
	panel.conn = conn
	return [panel, func() -> bool:
		panel.open(6, offers)
		panel.show_carried(carried)
		if page.is_empty():
			return true
		panel.show_tab(ExchangePanel.NEW)
		var rag: int = _ids["item.rag"]
		if page == "search":
			panel.search.text = "s"
			panel.search.text_changed.emit("s")
			return true
		if page == "sell":
			panel.select(1)
		else:
			panel.want(rag)
		panel.show_prices({"item": panel.picked, "guide": 14, "last": 13, "volume": 120, "limit": 1000, "bought": 40})
		if page == "buy":
			panel.set_amount(25)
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
