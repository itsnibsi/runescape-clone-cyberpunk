extends "res://scripts/ui/built_window.gd"
## The Exchange, over the middle of the screen, made from `content/ui/exchange.toml`: a page with your offers and a page
## to make one. The server holds the offers; this shows its last word. Here is what the file cannot say: what the rows
## of its two lists hold, which thing is picked and what an offer for it comes to.

const ItemCounts := preload("res://scripts/item_counts.gd")
const ItemIcons := preload("res://scripts/ui/item_icons.gd")
const Card := preload("res://scripts/ui/widgets/card.gd")
const Meter := preload("res://scripts/ui/widgets/meter.gd")
const ActionButton := preload("res://scripts/ui/widgets/action_button.gd")
const CURRENCY := "item.scrip"
## As `shared::inventory::MAX_STACK`.
const MAX_STACK := 2147483647
const OFFERS := 0
const NEW := 1
const BUY := 0
const SELL := 1
## How many things a search shows.
const FOUND := 3
const CARD := Vector2(246, 92)

var carried: InventoryPanel:
	get: return parts.carried
var search: LineEdit:
	get: return parts.search
var place_button: Button:
	get: return parts.place
var tab: int:
	get: return parts.pages.shown
## The item of the offer being made, or 0.
var picked := 0
var amount: int:
	get: return parts.how_many.amount
var price: int:
	get: return parts.for_each.amount

## The offers as last shown, each as the `exchange` event gives it.
var offers: Array = []
var slots := 0

var _side := BUY
var _prices := {}  # the last `exchange_prices` of what is picked
var _priced := false  # the player or the guide has set the price
var _things: Array = []  # `[name, id]` of all that can be offered for, by name
var _cards := {}  # offer slot -> {title, state, collect, cancel, make}
var _results: Array[Button] = []

func _init(library: RefCounted) -> void:
	super("exchange", library)
	needs = {"offers": "list", "found": "list", "pages": "tabs", "side": "choice", "search": "field", "carried": "slots",
		"how_many": "quantity", "for_each": "quantity", "place": "button"}
	visible = false
	first_say = func(_node: String, slot: int) -> bool:
		select(slot)
		return true
	acted.connect(func(_action: String) -> void: _place())
	rebuilt.connect(_wire)
	_wire()

## What the new controls need from here.
func _wire() -> void:
	carried.dim = func(slot: int) -> bool: return not _offerable(carried.info(slot))
	carried.moved.connect(func(_from: int, _to: int) -> void: _refresh())
	parts.side.chosen.connect(_turn_side)
	parts.side.show_pick(_side)
	search.text_changed.connect(func(_text: String) -> void: _find())
	parts.how_many.changed.connect(func(_amount: int) -> void: _refresh())
	parts.for_each.changed.connect(func(_amount: int) -> void:
		_priced = true
		_refresh())
	parts.pages.turned.connect(func(_page: int) -> void: stop_typing())
	_build_cards()
	_find()
	_refresh()

## The server says the Exchange is open, with `count` offer slots and these offers in them.
func open(count: int, list: Array) -> void:
	slots = count
	offers = list
	visible = true
	_unpick()
	_set_side(BUY)
	_build_cards()
	show_tab(OFFERS)

func show_offers(list: Array) -> void:
	offers = list
	_build_cards()
	_refresh()

func show_carried(items: Array) -> void:
	fill("inventory.slots", items)
	_refresh()

## The server's `exchange_prices`: what the picked item has been going for.
func show_prices(event: Dictionary) -> void:
	if event.item != picked:
		return
	_prices = event
	if not _priced:
		parts.for_each.amount = event.guide
		_priced = true
	_refresh()

func show_tab(index: int) -> void:
	parts.pages.show_page(index)

func tab_button(index: int) -> Button:
	return parts.pages.button(index)

func typing() -> bool:
	return search.has_focus() or parts.how_many.typing() or parts.for_each.typing()

func stop_typing() -> void:
	search.release_focus()
	parts.how_many.stop_typing()
	parts.for_each.stop_typing()

## Offer what is in a slot of the inventory for sale.
func select(slot: int) -> void:
	if not carried.items.has(slot) or not _offerable(carried.info(slot)):
		return
	_set_side(SELL)
	_pick(carried.items[slot].item)
	parts.how_many.amount = maxi(_held(picked), 1)
	_refresh()

## Offer to buy `item`.
func want(item: int) -> void:
	_set_side(BUY)
	_pick(item)

func set_amount(count: int) -> void:
	parts.how_many.amount = count
	_refresh()

func set_price(each: int) -> void:
	parts.for_each.amount = each
	_priced = true
	_refresh()

## The offer in offer slot `slot` as last shown, or nothing.
func offer(slot: int) -> Dictionary:
	for one: Dictionary in offers:
		if one.slot == slot:
			return one
	return {}

## What the card of offer slot `slot` reads.
func card_text(slot: int) -> String:
	var card: Dictionary = _cards.get(slot, {})
	return "" if card.is_empty() else "%s | %s" % [card.title.text, card.state.text]

func collect_button(slot: int) -> Button:
	return _cards[slot].collect

func cancel_button(slot: int) -> Button:
	return _cards[slot].cancel

func refusal_text() -> String:
	return shown_text("exchange.refusal")

func total_text() -> String:
	return shown_text("exchange.total")

## Which way the offer being made goes; the search is only for buying.
func _set_side(side: int) -> void:
	_side = side
	parts.side.show_pick(side)
	search.clear()
	_find()

func _turn_side(side: int) -> void:
	if side == _side:
		return
	_unpick()
	_set_side(side)
	_refresh()

func _pick(item: int) -> void:
	stop_typing()
	if item != picked:
		picked = item
		_prices = {}
		_priced = false
		parts.how_many.amount = 1
		parts.for_each.amount = 1
	_refresh()
	if conn != null:
		conn.exchange_ask(item)

func _unpick() -> void:
	stop_typing()
	picked = 0
	_prices = {}
	_priced = false
	parts.how_many.amount = 1
	parts.for_each.amount = 1

static func _offerable(def: Dictionary) -> bool:
	return def.get("tradeable", false) and def.get("key", "") != CURRENCY

func _def(item: int) -> Dictionary:
	return _library.item(item) if _library != null else {}

func _held(item: int) -> int:
	var total := 0
	for slot: int in carried.items:
		if carried.items[slot].item == item:
			total += carried.items[slot].count
	return total

func _scrip() -> int:
	var total := 0
	for slot: int in carried.items:
		if carried.info(slot).key == CURRENCY:
			total += carried.items[slot].count
	return total

## The lowest offer slot with nothing in it, or -1.
func _free_slot() -> int:
	for slot in slots:
		if offer(slot).is_empty():
			return slot
	return -1

## The search: what can be bought whose name holds what is typed.
func _find() -> void:
	if _things.is_empty() and _library != null:
		for id: int in _library.item_ids():
			var def := _def(id)
			if _offerable(def):
				_things.append([def.name, id])
		_things.sort_custom(func(a: Array, b: Array) -> bool: return a[0].naturalnocasecmp_to(b[0]) < 0)
	_results.clear()
	var rows := []
	var wanted := search.text.strip_edges().to_lower()
	search.editable = _side == BUY
	search.placeholder_text = "Search for something to buy" if _side == BUY else "Click it in your inventory"
	if _side == BUY and not wanted.is_empty():
		# What starts with it first: "scrap" finds scrap steel before anything made of scrap.
		var starts := _things.filter(func(t: Array) -> bool: return t[0].to_lower().begins_with(wanted))
		var holds := _things.filter(func(t: Array) -> bool: return t[0].to_lower().find(wanted) > 0)
		for thing: Array in (starts + holds).slice(0, FOUND):
			var button := Button.new()
			button.text = thing[0]
			button.alignment = HORIZONTAL_ALIGNMENT_LEFT
			button.focus_mode = Control.FOCUS_NONE
			button.mouse_default_cursor_shape = Control.CURSOR_POINTING_HAND
			button.pressed.connect(want.bind(thing[1]))
			_results.append(button)
			rows.append(button)
		if rows.is_empty():
			rows.append(_note("Nothing by that name."))
	fill_list("exchange.found", rows)

## The names the search shows, in order.
func found() -> Array:
	return _results.map(func(button: Button) -> String: return button.text)

func _build_cards() -> void:
	_cards.clear()
	var rows := []
	for slot in slots:
		rows.append(_card(slot))
	fill_list("exchange.offers", rows)

func _card(slot: int) -> Control:
	var stack := VBoxContainer.new()
	stack.add_theme_constant_override(&"separation", 2)
	var card := Card.make(stack)
	card.custom_minimum_size = CARD
	card.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	var one := offer(slot)
	var title := _line("Empty")
	var state := _note("")
	var buttons := HBoxContainer.new()
	buttons.add_theme_constant_override(&"separation", UiTheme.TIGHT)
	var collect := _button_for("Collect", func() -> void:
		if conn != null:
			conn.exchange_collect(slot))
	var cancel := _button_for("Call off", func() -> void:
		if conn != null:
			conn.exchange_cancel(slot))
	var make := _button_for("Make an offer", func() -> void: show_tab(NEW))
	_cards[slot] = {"title": title, "state": state, "collect": collect, "cancel": cancel, "make": make}
	if one.is_empty():
		title.add_theme_color_override(&"font_color", UiTheme.color("dim"))
		stack.add_child(title)
		var room := Control.new()
		room.size_flags_vertical = Control.SIZE_EXPAND_FILL
		stack.add_child(room)
		buttons.add_child(make)
		stack.add_child(buttons)
		return card
	var def := _def(one.item)
	var head := HBoxContainer.new()
	head.add_theme_constant_override(&"separation", UiTheme.TIGHT)
	var icon := TextureRect.new()
	icon.texture = ItemIcons.of(def.get("key", ""))
	icon.expand_mode = TextureRect.EXPAND_IGNORE_SIZE
	icon.stretch_mode = TextureRect.STRETCH_KEEP_ASPECT_CENTERED
	icon.custom_minimum_size = Vector2(28, 28)
	head.add_child(icon)
	var words := VBoxContainer.new()
	words.add_theme_constant_override(&"separation", 0)
	words.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	title.text = "%s %s" % ["Buying" if one.buying else "Selling", def.get("name", "something")]
	words.add_child(title)
	words.add_child(_note("%s of %s, at %s each" % [ItemCounts.short(one.traded), ItemCounts.short(one.quantity),
		ItemCounts.short(one.price)]))
	head.add_child(words)
	stack.add_child(head)
	stack.add_child(Meter.make(float(one.traded) / maxi(one.quantity, 1), UiTheme.color("amber"), 6.0))
	var waiting := PackedStringArray()
	if one.items > 0:
		waiting.append("%s x %s" % [ItemCounts.short(one.items), def.get("name", "something")])
	if one.scrip > 0:
		waiting.append("%s Scrip" % ItemCounts.short(one.scrip))
	if not waiting.is_empty():
		state.text = "Waiting: %s" % ", ".join(waiting)
		state.add_theme_color_override(&"font_color", UiTheme.color("amber"))
	elif one.off:
		state.text = "Called off."
	else:
		state.text = "Complete." if one.traded >= one.quantity else "Looking for a match."
	state.tooltip_text = state.text
	stack.add_child(state)
	collect.disabled = waiting.is_empty()
	cancel.disabled = one.off or one.traded >= one.quantity
	buttons.add_child(collect)
	buttons.add_child(cancel)
	stack.add_child(buttons)
	return card

static func _line(text: String) -> Label:
	var label := Label.new()
	label.text = text
	label.clip_text = true
	label.text_overrun_behavior = TextServer.OVERRUN_TRIM_ELLIPSIS
	label.mouse_filter = Control.MOUSE_FILTER_PASS
	return label

static func _note(text: String) -> Label:
	var label := _line(text)
	label.theme_type_variation = &"Note"
	return label

static func _button_for(text: String, pressed: Callable) -> Button:
	var button := ActionButton.make(text, pressed)
	button.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	return button

func _place() -> void:
	var slot := _free_slot()
	if slot < 0 or picked == 0 or not _why_not().is_empty():
		return
	stop_typing()
	var what := [slot, _side == BUY, picked, amount, price]
	chosen.emit({"kind": "panel", "run": func() -> void:
		asking.emit("exchange_place")
		conn.exchange_place.callv(what)
		show_tab(OFFERS)})

## Why the offer cannot be made as it stands, or "".
func _why_not() -> String:
	if picked == 0:
		return ""
	if _free_slot() < 0:
		return "Every offer slot is taken."
	if amount * price > MAX_STACK:
		return "More Scrip than there is room for."
	if _side == SELL:
		return "You don't have that many." if _held(picked) < amount else ""
	return "Not enough Scrip." if _scrip() < amount * price else ""

## Bring the form up to date with the pick, the pack and the prices.
func _refresh() -> void:
	var def := _def(picked) if picked != 0 else {}
	var money := _scrip()
	var most := 0
	if picked != 0:
		@warning_ignore("integer_division")
		most = _held(picked) if _side == SELL else mini(money, MAX_STACK) / maxi(price, 1)
	parts.how_many.offer(maxi(most, amount) if picked != 0 else 0)
	parts.for_each.preset = _prices.get("guide", 0)
	parts.for_each.offer(MAX_STACK if picked != 0 else 0)
	var nothing := "Pick something to buy." if _side == BUY else "Pick something to sell."
	tell("exchange.picked", def.name if picked != 0 else nothing, "" if picked != 0 else "dim")
	var guide: int = _prices.get("guide", 0)
	tell_price("exchange.guide", guide, guide, not _prices.is_empty())
	var going := ""
	if not _prices.is_empty():
		going = "Nothing traded yet." if _prices.last < 0 else "Last %s, %s traded lately." % [
			ItemCounts.short(_prices.last), ItemCounts.short(_prices.volume)]
		if _side == BUY:
			going += " Limit: %d of %d used." % [_prices.bought, _prices.limit]
	tell("exchange.going", going)
	var refusal := _why_not()
	tell("exchange.refusal", refusal)
	var total := amount * price if picked != 0 else 0
	var after := money - total if _side == BUY else money
	tell_price("exchange.money", money, after if refusal.is_empty() else money)
	tell_price("exchange.total", total, total, picked != 0)
	place_button.disabled = picked == 0 or not refusal.is_empty()
