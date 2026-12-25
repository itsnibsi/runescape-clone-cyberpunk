extends RefCounted
## Part of the UI smoke: windows built from files (`ui/built_window.gd`) are laid out as `docs/design/ui-format.md` says,
## and their widgets answer. Each check returns "" or what is wrong.

const BuiltWindow := preload("res://scripts/ui/built_window.gd")
const BankPanel := preload("res://scripts/ui/bank_panel.gd")
const EquipmentPanel := preload("res://scripts/ui/equipment_panel.gd")
const CharacterPanel := preload("res://scripts/ui/character_panel.gd")
const JournalPanel := preload("res://scripts/ui/journal_panel.gd")
const CombatPanel := preload("res://scripts/ui/combat_panel.gd")
const AbilityBook := preload("res://scripts/ui/ability_book.gd")
const AbilityState := preload("res://scripts/ui/ability_state.gd")
const ChatBox := preload("res://scripts/chat_box.gd")
const MessageBox := preload("res://scripts/message_box.gd")
const SkillsPanel := preload("res://scripts/ui/skills_panel.gd")
const ShopPanel := preload("res://scripts/ui/shop_panel.gd")
const UiTheme := preload("res://scripts/ui/ui_theme.gd")
const ContentFolder := preload("res://scripts/content_folder.gd")
const SecondTheme := preload("res://scripts/gallery/second_theme.gd")
const UiWatch := preload("res://scripts/ui/ui_watch.gd")
const States := preload("res://scripts/gallery/states.gd")

var _host: Node
var _library: RefCounted

func check(host: Node) -> Variant:
	_host = host
	_library = ClassDB.instantiate("ContentLibrary")
	if not _library.load(ContentFolder.path()):
		return "content: %s" % _library.last_error()
	for part: Callable in [_files, _layout, _answers, _sums, _shop, _bank_layout, _bank_menus, _inventory, _equipment, _skills, _character, _combat, _journal, _abilities, _messages, _reload, _second_look, _watch]:
		var wrong: Variant = await part.call()
		if not (wrong is String and wrong.is_empty()):
			return "kit: %s" % wrong
	return ""

func _files() -> Variant:
	if UiTheme.files.windows() != PackedStringArray(["abilities", "bank", "character", "combat", "equipment", "exchange", "inventory", "journal", "messages", "shop", "skills", "trade"]):
		return "the windows are %s" % [UiTheme.files.windows()]
	if not UiTheme.files.window("nothing").is_empty():
		return "a window that is not there is described"
	var files := _read(FileAccess.get_file_as_string(States.KIT).replace("across = 4,", "acros = 4,"))
	if not files.last_error().contains("acros") or not files.windows().is_empty():
		return "a broken file said '%s'" % files.last_error()
	return ""

func _read(kit: String) -> RefCounted:
	var files: RefCounted = ClassDB.instantiate("UiFiles")
	files.load_with(ContentFolder.path(), "ui/kit.toml", kit)
	return files

func _show(files: RefCounted, size := Vector2.ZERO) -> BuiltWindow:
	var made := BuiltWindow.new("kit", _library, files)
	_host.add_child(made)
	made.size = size
	var items := range(28).map(func(slot: int) -> Dictionary: return {"slot": slot, "item": _library.item_ids()[slot], "count": 2})
	for data: String in ["inventory.slots", "bank.slots"]:
		made.fill(data, items)
	return made

func _settled() -> void:
	for i in 3:
		await _host.get_tree().process_frame

## The sampler, wide enough that what is left over is shared.
func _layout() -> Variant:
	var kit := _show(_read(FileAccess.get_file_as_string(States.KIT)), Vector2(800, 600))
	await _settled()
	var p := kit.parts
	if p.all.size != Vector2(800, 600):
		return "a docked root does not take the whole frame: %s" % p.all.size
	if absf(p.left.size.x - p.right.size.x) > 1.0 or p.left.size.x < 200.0:
		return "two that fill are %s and %s wide" % [p.left.size.x, p.right.size.x]
	if p.short.size.x != 90.0 or p.fit.size.x != p.fit.get_combined_minimum_size().x:
		return "a size in points is %s, one that fits %s" % [p.short.size.x, p.fit.size.x]
	if p.fit.position.x - 90.0 != 6.0 or p.controls.position.y - p.sizes.get_rect().end.y != UiTheme.GAP:
		return "the gaps are %s and %s" % [p.fit.position.x - 90.0, p.controls.position.y - p.sizes.get_rect().end.y]
	for square: String in ["bag", "shut"]:
		if p[square].size != Vector2(26, 26):
			return "the button `%s` is stretched to %s" % [square, p[square].size]
	if p.fixed.columns() != 4 or p.fixed.size.x != 172.0 or p.fixed.slot_rect(0).position.x != p.fixed.global_position.x - 2.0:
		return "4 across is %s across, %s wide, from %s" % [p.fixed.columns(), p.fixed.size.x, p.fixed.slot_rect(0).position]
	if p.centred.size.x < 250.0 or p.centred.columns() != int(p.centred.size.x / 40.0):
		return "slots that flow are %s across in %s" % [p.centred.columns(), p.centred.size.x]
	var names: PackedStringArray = _library.gear_slots()
	for placed: Array in [["Head", 0, 0], ["Pocket", 1, 0], ["Back", 2, 0], ["Ring", 2, 3]]:
		var at: Vector2 = p.worn.slot_rect(names.find(placed[0])).position - p.worn.global_position
		if p.worn.size.x != 120.0 or at != Vector2(placed[1], placed[2]) * 40.0:
			return "the %s slot is at %s of %s" % [placed[0], at, p.worn.size]
	if p.heading.get_theme_font_size("font_size") != UiTheme.type_of("title").size or not p.caps.uppercase \
			or p.note.get_theme_color("font_color") != UiTheme.ink("note"):
		return "a label is not in its style"
	if p.card.get_theme_stylebox("panel") != UiTheme.style_box("card"):
		return "a panel is not in its style"
	var before: Vector2 = kit.get_combined_minimum_size()
	p.pages.button(1).pressed.emit()
	await _settled()
	if kit.get_combined_minimum_size() != before or p.words.size != p.grids.size or p.grids.visible or not p.words.visible:
		return "turning a page moves things: %s to %s" % [before, kit.get_combined_minimum_size()]
	if kit.is_shown("grids") or not kit.is_shown("words"):
		return "the window does not know which page is shown"
	kit.queue_free()
	return ""

func _answers() -> Variant:
	var kit := _show(_read(FileAccess.get_file_as_string(States.KIT)))
	await _settled()
	var p := kit.parts
	var said := Heard.new()
	kit.conn = said
	p.centred.moved.emit(1, 2)
	if said.heard != [["move_item", {"from": 1, "to": 2, "item": p.centred.items[2].item}]]:
		return "a drag sent %s" % [said.heard]
	p.fixed.clicked.emit(3)  # no menu, so nothing happens
	p.shut.pressed.emit()
	if kit.visible:
		return "the cross does not close it"
	kit.visible = true
	said.free()
	if not p.fixed.fixed or p.centred.fixed:
		return "`drag` does not say what can be dragged"
	if p.amount.amount != 2 or p.amount.label.text != "How many":
		return "the first amount is %s" % p.amount.amount
	p.amount.button(BuiltWindow.AmountRow.ALL).pressed.emit()
	var words: Array = p.amount.entries("Take", {}, func(_n: int) -> void: pass).map(func(e: Dictionary) -> String: return e.get("verb", e.kind))
	if words != ["Take All", "Take 2", "Take 50", "Take X…", "examine", "cancel"]:
		return "the amounts offer %s" % [words]
	p.search.text = _library.item(_library.item_ids()[27]).name
	p.search.text_changed.emit(p.search.text)
	if p.fixed.fade.call(27) or not p.fixed.fade.call(0) or p.fixed.scroll_vertical == 0:
		return "a search does not show what it finds"
	p.search.grab_focus()
	p.search.text_submitted.emit("")
	if p.search.has_focus():
		return "Enter does not leave the search"
	kit.queue_free()
	return ""

## A quantity, a price and words that the game fills in.
func _sums() -> Variant:
	var kit := _show(_read(FileAccess.get_file_as_string(States.KIT)), Vector2(800, 600))
	kit.parts.pages.show_page(1)
	await _settled()
	var many: BuiltWindow.Quantity = kit.parts.how_many
	var chosen := []
	many.changed.connect(func(n: int) -> void: chosen.append(n))
	if not many.more.disabled or many.box.editable or many.amount != 1:
		return "a quantity of nothing can be changed"
	many.offer(3)
	for button: Button in [many.more, many.fewer, many.fewer, many.all]:
		button.pressed.emit()
	many.box.text_changed.emit("99")
	many.box.text_changed.emit("x")
	if chosen != [2, 1, 1, 3, 3, 1]:
		return "a quantity went through %s" % [chosen]
	many.offer(0)
	if kit.shown_text("shop.name") != "Not told yet":
		return "a label not told anything reads '%s'" % kit.shown_text("shop.name")
	kit.tell("shop.name", "")
	if kit.parts.told.visible:
		return "a label with nothing to say still takes room"
	kit.tell("shop.name", "Bel's stall", "amber")
	kit.tell_price("shop.total", 150000, 150010)
	if kit.shown_text("shop.total") != "Total 150K each" or kit.parts.told.get_theme_color(&"font_color") != UiTheme.AMBER:
		return "a price reads '%s'" % kit.shown_text("shop.total")
	kit.tell_price("shop.total", 5, 2)
	if kit.shown_text("shop.total") != "Total 5 each → 2":
		return "a price that changes reads '%s'" % kit.shown_text("shop.total")
	kit.tell_price("shop.total", 0, 0, false)
	if kit.parts.price.visible:
		return "a price that is not known still takes room"
	kit.queue_free()
	return ""

## The shop from its file: what it sends, and that made again it keeps its page, its pick and its sums.
func _shop() -> Variant:
	var shop := ShopPanel.new(_library)
	var said := Heard.new()
	shop.conn = said
	_host.add_child(shop)
	var run := func(entry: Dictionary) -> void: entry.run.call()
	shop.chosen.connect(run)
	var hat: int = _library.id_of("item.hard_hat")
	var scrip: int = _library.id_of("item.scrip")
	shop.show_carried([{"slot": 0, "item": scrip, "count": 1000}, {"slot": 3, "item": hat, "count": 2}])
	shop.open(0, [{"slot": 5, "item": hat, "count": 9}])
	await _settled()
	shop.shelf.clicked.emit(5)
	shop.plus_button.pressed.emit()
	var before := [shop.size, shop.money_text(), shop.total_text(), shop.name_label.text, shop.quantity]
	var wrong := shop.reload(UiTheme.files)
	await _settled()
	var after := [shop.size, shop.money_text(), shop.total_text(), shop.name_label.text, shop.quantity]
	if not wrong.is_empty() or before != after or shop.quantity != 2 or shop.shelf.selected != 5:
		return "made again the shop went from %s to %s %s" % [before, after, wrong]
	shop.tab_button(0).pressed.emit()
	if shop.shelf.selected != 5 or shop.trade_button.text != "Buy 2":
		return "pressing the open page left slot %d picked and the button '%s'" % [shop.shelf.selected, shop.trade_button.text]
	shop.trade_button.pressed.emit()
	shop.entries("shelf", 5)[3].run.call()
	shop.show_tab(1)
	if not shop.carried.is_dimmed(0) or shop.entries("carried", 0).size() != 2:
		return "Scrip can be sold"
	shop.carried.clicked.emit(3)
	shop.trade_button.pressed.emit()
	shop.close_button.pressed.emit()
	var wanted := [["buy", {"slot": 5, "item": hat, "amount": 2}], ["buy", {"slot": 5, "item": hat, "amount": 4294967295}],
		["sell", {"slot": 3, "item": hat, "amount": 1}], ["shop_close", {}]]
	if said.heard != wanted or shop.visible:
		return "the shop sent %s" % [said.heard]
	shop.queue_free()
	said.free()
	return ""

## Where the bank's parts were when it was still laid out in code: `bank.toml` says the same.
func _bank_layout() -> Variant:
	var bank := BankPanel.new(_library)
	_host.add_child(bank)
	bank.open([])
	await _settled()
	var wanted := {"heading": Rect2(14, 14, 646, 26), "shut": Rect2(664, 14, 26, 26), "search": Rect2(14, 48, 492, 26),
		"stored": Rect2(14, 78, 492, 320), "picks": Rect2(14, 402, 492, 34), "bank_all": Rect2(520, 402, 170, 34)}
	for part: String in wanted:
		if bank.parts[part].get_global_rect() != wanted[part]:
			return "the bank's `%s` is at %s, not %s" % [part, bank.parts[part].get_global_rect(), wanted[part]]
	var slots := [bank.size, bank.carried.slot_rect(0).position, bank.carried.slot_rect(27).position]
	bank.show_tab(1)
	await _settled()
	slots += [bank.gear.slot_rect(0).position, bank.gear.slot_rect(9).position]
	if slots != [Vector2(704, 450), Vector2(518, 86), Vector2(638, 326), Vector2(581, 86), Vector2(629, 278)]:
		return "the bank's size and slots are %s" % [slots]
	bank.queue_free()
	return ""

## What each part of the bank offers and sends. The rules themselves are tested in `shared::ui`.
func _bank_menus() -> Variant:
	var bank := BankPanel.new(_library)
	var said := Heard.new()
	bank.conn = said
	_host.add_child(bank)
	var hat: int = _library.id_of("item.hard_hat")
	bank.fill("inventory.slots", [{"slot": 2, "item": hat, "count": 1}])
	bank.fill("equipment.slots", [{"slot": 0, "item": hat, "count": 1}])
	bank.open([{"slot": 4, "item": hat, "count": 9}])
	await _settled()
	var chosen := []
	bank.chosen.connect(func(entry: Dictionary) -> void: chosen.append(entry))
	bank.picks.button(5).pressed.emit()
	bank.grid.clicked.emit(4)
	bank.grid.clicked.emit(5)  # nothing there
	bank.carried.clicked.emit(2)
	if chosen.map(func(e: Dictionary) -> String: return "%s %s" % [e.verb, e.target.name]) != ["Withdraw 5 Hard hat", "Deposit 5 Hard hat"]:
		return "clicks in the bank choose %s" % [chosen]
	# The worn hat's place on the page that is not on show lies over the carried hat.
	var there: Array = bank.entries_at(bank.gear.slot_rect(0).get_center())
	if there.is_empty() or there[0].verb != "Deposit 5" or bank.entries_at(bank.grid.slot_rect(4).get_center()).size() != 8 \
			or not bank.entries_at(bank.grid.slot_rect(5).get_center()).is_empty():
		return "the bank offers %s" % [there]
	bank.deposit_all.pressed.emit()
	bank.show_tab(1)
	await _settled()
	there = bank.entries_at(bank.gear.slot_rect(0).get_center())
	if there.size() != 3 or there[0].verb != "Deposit":  # the carried hat, out of sight there, would answer with amounts
		return "over the worn hat the bank offers %s" % [there]
	bank.deposit_all.pressed.emit()
	bank.grid.clicked.emit(4)
	bank.gear.clicked.emit(0)
	# The bank closes up while the menu is open: what was asked for is what is sent.
	bank.fill("bank.slots", [])
	for entry: Dictionary in chosen:
		entry.run.call()
	bank.open([{"slot": 4, "item": hat, "count": 9}])
	var typed: Dictionary = bank.entries("stored", 4)[5]
	typed.run.call()
	if typed.verb != "Withdraw X…" or not bank.picks.typing():
		return "`%s` does not ask how many" % typed.verb
	bank.picks._typed.text_submitted.emit("12")
	bank.close_button.pressed.emit()
	var wanted := [["deposit_all", {"worn": false}], ["deposit_all", {"worn": true}],
		["withdraw", {"slot": 4, "item": hat, "amount": 5}], ["deposit", {"slot": 2, "item": hat, "amount": 5}],
		["bank_equip", {"slot": 4, "item": hat, "action": "Wear"}], ["deposit_worn", {"slot": 0, "item": hat}],
		["withdraw", {"slot": 4, "item": hat, "amount": 12}], ["bank_close", {}]]
	if said.heard != wanted or bank.visible:
		return "the bank sent %s" % [said.heard]
	bank.queue_free()
	said.free()
	return ""

## What the inventory offers and sends, and that using one thing on another comes before both.
func _inventory() -> Variant:
	var bag := BuiltWindow.new("inventory", _library)
	var said := Heard.new()
	bag.conn = said
	_host.add_child(bag)
	bag.size = Vector2(212, 300)
	if bag.window.home != Rect2(1700, 624, 212, 328) or bag.window.min != Vector2(160, 100):
		return "the inventory starts at %s, no smaller than %s" % [bag.window.home, bag.window.min]
	var hat: int = _library.id_of("item.hard_hat")
	var scrap: int = _library.id_of("item.scrap_steel")
	bag.fill("inventory.slots", [{"slot": 1, "item": hat, "count": 1}, {"slot": 6, "item": scrap, "count": 1}])
	await _settled()
	var words := func(slot: int) -> Array:
		return bag.entries("bag", slot).map(func(e: Dictionary) -> String: return e.get("verb", e.kind))
	if words.call(1) != ["Wear", "use", "Drop", "examine", "cancel"] or words.call(6) != ["use", "Drop", "examine", "cancel"]:
		return "the inventory offers %s and %s" % [words.call(1), words.call(6)]
	var chosen := []
	bag.chosen.connect(func(entry: Dictionary) -> void: chosen.append([entry.kind, entry.target.slot]))
	var asked := []
	bag.asking.connect(func(intent: String) -> void: asked.append(intent))
	bag.parts.bag.clicked.emit(6)
	var first := []
	bag.first_say = func(_node: String, slot: int) -> bool:
		first.append(slot)
		return slot != 1
	for slot: int in [6, 3, 1]:
		bag.parts.bag.clicked.emit(slot)
	if chosen != [["use", 6], ["panel", 1]] or first != [6, 3, 1]:
		return "clicks in the inventory choose %s, with the first say on %s" % [chosen, first]
	for line: int in [0, 2]:
		bag.entries("bag", 1)[line].run.call()
	bag.parts.bag.moved.emit(1, 6)
	var got := [said.heard.map(func(h: Array) -> String: return h[0]), said.heard[0][1].action, said.heard[2][1].from, asked]
	if got != [["item_action", "drop", "move_item"], "Wear", 1, ["item_action", "drop", "move_item"]]:
		return "the inventory sent %s" % [said.heard]
	bag.queue_free()
	said.free()
	return ""

## What is worn comes off with a click, an implant only has a menu, and what is scrolled away cannot be pointed at.
func _equipment() -> Variant:
	var worn := EquipmentPanel.new(_library)
	var said := Heard.new()
	worn.conn = said
	_host.add_child(worn)
	worn.size = Vector2(202, 339)
	var hat: int = _library.id_of("item.hard_hat")
	var implant: int = Array(_library.item_ids()).filter(func(id: int) -> bool: return _library.item(id).get("load", 0) > 0)[0]
	worn.show_items([{"slot": 0, "item": hat, "count": 1}])
	worn.show_implants([{"slot": 5, "item": implant, "count": 1}])
	worn.show_charge(45)
	worn.show_constitution(10)
	await _settled()
	var chosen := []
	worn.chosen.connect(func(entry: Dictionary) -> void:
		chosen.append(entry.get("verb", entry.kind))
		entry.run.call())
	worn.gear.clicked.emit(0)
	worn.implants.clicked.emit(5)
	if chosen != ["Unequip"] or said.heard.map(func(h: Array) -> Array: return [h[0], h[1].slot]) != [["unequip", 0]]:
		return "clicks on what is worn choose %s and send %s" % [chosen, said.heard]
	if worn.entries("implants", 5).map(func(e: Dictionary) -> String: return e.kind) != ["examine", "cancel"]:
		return "an implant offers %s" % [worn.entries("implants", 5)]
	var sums := [worn.shown_text("implants.load"), worn.shown_text("implants.charge")]
	if sums != ["Load %d / %d" % [_library.item(implant).load, _library.implant_capacity(10)], "Charge 45%"]:
		return "the implants say %s" % [sums]
	var hat_at := worn.slot_rect(0).get_center()
	var there := worn.entries_at(hat_at).size()
	worn.show_tab(1)
	if there != 3 or not worn.entries_at(hat_at).is_empty():
		return "the hat offers %d things, and %d behind the other tab" % [there, worn.entries_at(hat_at).size()]
	worn.show_tab(0)
	worn.size = Vector2(202, 90)
	await _settled()
	var feet: Vector2 = worn.slot_rect(4).get_center()
	if worn.slot_under(feet) != -1:
		return "a slot scrolled out of sight can be pointed at"
	worn.queue_free()
	said.free()
	return ""

## The game's rows are in the lists, also after the window is made again, and "Back" leaves a ladder.
func _skills() -> Variant:
	var panel := SkillsPanel.new()
	_host.add_child(panel)
	panel.show_skills(["Salvaging", "Fishing"].map(func(skill: String) -> Dictionary:
		return {"name": skill, "level": 5, "max": 99, "xp": 450, "floor": 388, "next": 512}))
	panel.open_ladder("Fishing")
	var seen := func() -> Array:
		return [panel.parts.tiles.get_child_count(), panel.parts.rungs.get_child_count(), panel.parts.overview.visible, panel.parts.ladder.visible]
	var ladder: Array = seen.call()
	var said: String = panel.reload(UiTheme.files)
	var again: Array = seen.call()
	panel.parts.back.pressed.emit()
	if not said.is_empty() or ladder != [2, 2, false, true] or again != ladder or seen.call() != [2, 0, true, false]:
		return "the skills show %s, made again %s, and after Back %s %s" % [ladder, again, seen.call(), said]
	if panel.total_text() != "10" or panel.parts.health_card.tooltip_text.is_empty():
		return "the skills total %s, and health says '%s'" % [panel.total_text(), panel.parts.health_card.tooltip_text]
	panel.queue_free()
	return ""

## The character window made again keeps its figures.
func _character() -> Variant:
	var panel := CharacterPanel.new()
	_host.add_child(panel)
	panel.show_health(7, 10)
	var said: String = panel.reload(UiTheme.files)
	if not said.is_empty() or panel.figure("Health") != "7/10":
		return "the character made again holds %s %s" % [panel.figure("Health"), said]
	panel.queue_free()
	return ""

## The combat window made again keeps the weapon, its styles and the choices, and its buttons still say what they did.
func _combat() -> Variant:
	var panel := CombatPanel.new()
	_host.add_child(panel)
	panel.show_figures("Nail gun", {"level": 3, "max_hit": 9, "gun": true})
	panel.show_style(2)
	panel.show_retaliate(false)
	var said: String = panel.reload(UiTheme.files)
	var picked := []
	panel.style_chosen.connect(func(style: int) -> void: picked.append(style))
	panel.retaliate_chosen.connect(func(on: bool) -> void: picked.append(on))
	var kept := [panel.shown_text("combat.weapon"), panel.chosen_style(), panel.retaliates(), panel.parts.style.visible, panel.parts.gun_style.visible]
	panel.style_button(1).pressed.emit()
	panel.retaliate_button(true).pressed.emit()
	if not said.is_empty() or kept != ["Nail gun", 2, false, false, true] or picked != [1, true]:
		return "the combat window made again holds %s and said %s %s" % [kept, picked, said]
	panel.queue_free()
	return ""

## The journal made again keeps its filter, order, search and rows.
func _journal() -> Variant:
	var panel := JournalPanel.new()
	_host.add_child(panel)
	panel.show_quests([["Beta", "active"], ["Alpha", "active"], ["Gamma", "new"]].map(func(quest: Array) -> Dictionary:
		return {"name": quest[0], "state": quest[1], "text": "Go on."}))
	panel.parts.order.pressed.emit()
	panel.parts.filter.select(2)
	panel.parts.filter.item_selected.emit(2)
	var set_so := panel.shown().duplicate()
	panel.parts.search.text = "alp"
	panel.parts.search.text_changed.emit("alp")
	var said: String = panel.reload(UiTheme.files)
	var kept := [panel.parts.filter.picked, panel.parts.order.text, panel.parts.search.text, panel.parts.quests.get_child_count()]
	if not said.is_empty() or set_so != ["Alpha", "Beta"] or kept != [2, "A-Z", "alp", 1] or panel.shown() != ["Alpha"]:
		return "the journal showed %s, and made again %s %s %s" % [set_so, kept, panel.shown(), said]
	panel.queue_free()
	return ""

## The abilities made again are all there, and still say what was clicked.
func _abilities() -> Variant:
	var state := AbilityState.new()
	state.load_from(_library)
	var book := AbilityBook.new(state)
	_host.add_child(book)
	state.set_levels({"Attack": 99})
	var before := [book.tabs(), book.keys_shown()]
	var said: String = book.reload(UiTheme.files)
	var heard := []
	book.clicked.connect(func(key: String) -> void: heard.append(key))
	var press := InputEventMouseButton.new()
	press.button_index = MOUSE_BUTTON_LEFT
	press.pressed = true
	var first: String = book.keys_shown()[0]
	book._cells[first].gui_input.emit(press)
	press = press.duplicate()
	press.pressed = false
	book._cells[first].gui_input.emit(press)
	var rows: int = book.parts.book.get_child_count()
	if not said.is_empty() or before != [book.tabs(), book.keys_shown()] or rows != book.tabs().size() * 3 or heard != [first]:
		return "the abilities were %s, and made again %s in %d rows; heard %s %s" % [before, book.tabs(), rows, heard, said]
	book.queue_free()
	return ""

## The messages made again keep their lines and what is typed, and Send still sends it.
func _messages() -> Variant:
	var log_box := MessageBox.new()
	var chat := ChatBox.new(log_box)
	_host.add_child(chat)
	log_box.add_line("Hello.", "Al")
	chat.max_chars = 40
	chat.input.text = "On my way"
	var sent := []
	chat.send = func(text: String) -> bool:
		sent.append(text)
		return true
	var said: String = chat.reload(UiTheme.files)
	var kept := [log_box.lines(), chat.well.is_ancestor_of(log_box), chat.input.text, chat.input.max_length]
	chat.send_button.pressed.emit()
	if not said.is_empty() or kept != [PackedStringArray(["Al: Hello."]), true, "On my way", 40] or sent != ["On my way"] or not chat.input.text.is_empty():
		return "the messages made again hold %s, sent %s %s" % [kept, sent, said]
	chat.queue_free()
	return ""

## The bank with `change` made to its file, `[from, to]`.
func _changed_bank(change: Array) -> RefCounted:
	var text := FileAccess.get_file_as_string(ContentFolder.path().path_join("ui/bank.toml"))
	var files: RefCounted = ClassDB.instantiate("UiFiles")
	files.load_with(ContentFolder.path(), "ui/bank.toml", text.replace(change[0], change[1]))
	return files

## A window made again keeps what the player had set, and one that would lose a part the code needs is left alone.
func _reload() -> Variant:
	var bank := BankPanel.new(_library)
	var said := Heard.new()
	bank.conn = said
	_host.add_child(bank)
	var hat: int = _library.id_of("item.hard_hat")
	bank.open(range(300).map(func(slot: int) -> Dictionary: return {"slot": slot, "item": hat, "count": 1}))
	bank.fill("inventory.slots", [{"slot": 2, "item": hat, "count": 1}])
	await _settled()
	bank.show_tab(1)
	bank.picks.pick(10)
	bank.search.text = "hat"
	bank.grid.scroll_vertical = 80
	await _settled()
	var before := [bank.size, bank.grid.scroll_vertical]
	var old := bank.grid
	var wrong := bank.reload(_changed_bank(["search = { type", "find = { type"]))
	if wrong.is_empty() or bank.grid != old:
		return "a bank file that does not hold together was taken up"
	wrong = bank.reload(_changed_bank(["picks = { type = \"amount\", text = \"Amount\", choices = [1, 5, 10, \"all\"], height = 34 }",
		"picks = { type = \"amount\", text = \"How many\", choices = [1, 10, \"all\"], height = 34 }"]))
	if not wrong.is_empty():
		return "the changed bank was refused: %s" % wrong
	await _settled()
	if bank.grid == old or bank.picks.label.text != "How many":
		return "the changed bank is not on screen"
	if [bank.size, bank.grid.scroll_vertical] != before or before[1] == 0:
		return "size and scrolling were %s and are %s" % [before, [bank.size, bank.grid.scroll_vertical]]
	if bank.tab != 1 or bank.picks.amount != 10 or bank.search.text != "hat" or not bank.visible:
		return "after a reload: page %s, amount %s, search '%s'" % [bank.tab, bank.picks.amount, bank.search.text]
	if bank.grid.items.size() != 300 or bank.carried.items.size() != 1:
		return "after a reload the bank holds %s and %s things" % [bank.grid.items.size(), bank.carried.items.size()]
	bank.deposit_all.pressed.emit()
	if said.heard != [["deposit_all", {"worn": true}]]:
		return "after a reload the bank sent %s" % [said.heard]
	bank.queue_free()
	said.free()
	return ""

## Another look is only data: it is taken up and put back, and what is on screen follows.
func _second_look() -> Variant:
	var was := [UiTheme.files, UiTheme.TEXT, UiTheme.PAD, UiTheme.FONT_TITLE]
	var second := SecondTheme.files()
	if second == null:
		return "the second look does not read"
	var bank := BankPanel.new(_library)
	_host.add_child(bank)
	bank.open([])
	await _settled()
	var size := bank.size
	var wrong := UiTheme.use(second, "second")
	if wrong.is_empty():
		wrong = BuiltWindow.reload_all(_host.get_tree())
	await _settled()
	var now := [UiTheme.TEXT == was[1], UiTheme.PAD, UiTheme.FONT_TITLE, bank.size.x > size.x,
		bank.title_label.get_theme_color(&"font_color") == UiTheme.ink("title")]
	var back := UiTheme.use(was[0], "base") + BuiltWindow.reload_all(_host.get_tree())
	await _settled()
	if not wrong.is_empty() or not back.is_empty():
		return "changing the look said '%s%s'" % [wrong, back]
	if now != [false, 20, 20, true, true]:
		return "the second look gave %s" % [now]
	if [UiTheme.files, UiTheme.TEXT, UiTheme.PAD, UiTheme.FONT_TITLE] != was or bank.size != size:
		return "the first look did not come back"
	if UiTheme.use(was[0], "nothing").is_empty() or UiTheme.TEXT != was[1]:
		return "a look that is not there was taken up"
	bank.queue_free()
	return ""

## A changed file is taken up once, and only when it has stopped changing.
func _watch() -> Variant:
	var folder := OS.get_cache_dir().path_join("last-neon-ui-watch-%s" % OS.get_process_id())
	DirAccess.make_dir_recursive_absolute(folder)
	var file := folder.path_join("one.toml")
	var write := func(text: String) -> void: FileAccess.open(file, FileAccess.WRITE).store_string(text)
	write.call("a")
	var watch := UiWatch.new()
	watch.folder = folder
	var told := []
	watch.reloaded.connect(func(wrong: String) -> void: told.append(wrong))
	_host.add_child(watch)
	watch.stop()
	var counts := []
	for text: String in ["", "", "", "b", "c", "", ""]:
		if not text.is_empty():
			write.call(text)
		watch.check()
		counts.append(told.size())
	watch.queue_free()
	DirAccess.remove_absolute(file)
	DirAccess.remove_absolute(folder)
	if counts != [0, 1, 1, 1, 1, 2, 2] or told != ["", ""]:
		return "the watch took up %s, saying %s" % [counts, told]
	await _settled()
	return ""

## Stands in for the connection.
class Heard extends Node:
	var heard := []

	func send_intent(name_of: String, args: Dictionary) -> bool:
		heard.append([name_of, args])
		return true
