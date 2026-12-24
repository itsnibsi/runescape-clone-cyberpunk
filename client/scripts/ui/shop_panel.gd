extends "res://scripts/ui/built_window.gd"
## A shop, over the middle of the screen, made from `content/ui/shop.toml`: a Buy page with its shelf and a Sell page with
## the inventory. A click picks something, and the strip below chooses how many, says what it costs or fetches, and trades.
## Here is what the file cannot say: which thing is picked, the sums, and why something cannot be traded.

const ItemCounts := preload("res://scripts/item_counts.gd")
## As `shared::shop::SHOP_SLOTS`.
const SHOP_SLOTS := 40
const CURRENCY := "item.scrip"
const BUY := 0
const SELL := 1

var shelf: InventoryPanel:
	get: return parts.shelf
var carried: InventoryPanel:
	get: return parts.carried
var close_button: Button:
	get: return parts.shut
var trade_button: Button:
	get: return parts.trade
var minus_button: Button:
	get: return parts.how_many.fewer
var plus_button: Button:
	get: return parts.how_many.more
var max_button: Button:
	get: return parts.how_many.all
## The file may leave these two out.
var title_label: Label:
	get: return parts.get("heading")
var name_label: Label:
	get: return parts.get("picked")
## How many the trade button trades.
var quantity: int:
	get: return parts.how_many.amount
var tab: int:
	get: return parts.pages.shown

var _keeper := "The shop"
var _buy_back := 0  # above 0 at a buy-back counter: how many times the usual price it asks
var _picked := -1  # the slot picked on the shown page, or -1
var _page := -1  # the page last turned to
var _item := 0  # and what is in it

func _init(library: RefCounted) -> void:
	super("shop", library)
	needs = {"shelf": "slots", "carried": "slots", "pages": "tabs", "how_many": "quantity", "trade": "button", "shut": "button"}
	visible = false
	first_say = func(_node: String, slot: int) -> bool:
		select(slot)
		return true
	acted.connect(func(_action: String) -> void: _trade())
	rebuilt.connect(_wire)
	_wire()

## What the new controls need from here.
func _wire() -> void:
	carried.dim = func(slot: int) -> bool: return carried.info(slot).get("sell_price", 0) <= 0
	carried.moved.connect(func(_from: int, _to: int) -> void: _refresh())
	parts.how_many.changed.connect(func(_amount: int) -> void: _refresh())
	parts.pages.turned.connect(_on_turned)
	parts.pages.button(SELL).visible = _buy_back == 0
	_refresh()

## The server says shop `id` is open, with this on its shelf.
func open(id: int, items: Array) -> void:
	var def: Dictionary = _library.shop(id) if _library != null else {}
	tell("shop.name", def.get("name", "Shop"))
	_keeper = def.get("keeper", "")
	_buy_back = def.get("buy_back", 0)
	parts.pages.button(SELL).visible = _buy_back == 0
	if _keeper.is_empty():
		_keeper = "The shop"
	fill("shop.slots", items)
	shelf.scroll_vertical = 0
	visible = true
	_unpick()
	show_tab(BUY)

func show_shelf(items: Array) -> void:
	fill("shop.slots", items)
	_refresh()

func show_carried(items: Array) -> void:
	fill("inventory.slots", items)
	_refresh()

func show_tab(index: int) -> void:
	parts.pages.show_page(index)

func tab_button(index: int) -> Button:
	return parts.pages.button(index)

func title() -> String:
	return shown_text("shop.name")

func total_text() -> String:
	return shown_text("shop.total")

func money_text() -> String:
	return shown_text("shop.money")

func refusal_text() -> String:
	return shown_text("shop.refusal")

func typing() -> bool:
	return parts.how_many.typing()

func stop_typing() -> void:
	parts.how_many.stop_typing()

## Pick what is in a slot of the shown page. What the shop will not buy cannot be picked.
func select(slot: int) -> void:
	var grid := _grid()
	if not grid.items.has(slot) or (tab == SELL and carried.is_dimmed(slot)):
		return
	stop_typing()
	var item: int = grid.items[slot].item
	if item != _item:
		parts.how_many.amount = 1
	_picked = slot
	_item = item
	_refresh()

## The tooltip for a screen point: `{words: [[text, color]], note, scrip}`, or empty. `scrip` marks a price.
func tip_at(point: Vector2) -> Dictionary:
	var grid := _grid()
	var slot := grid.slot_under(point)
	if not grid.items.has(slot) or grid.dragging():
		return {}
	var def := grid.info(slot)
	var price := _price(def)
	var words := [[def.name, UiTheme.NAME_ITEM]]
	if tab == SELL and price <= 0:
		return {"words": words, "note": "%s won't buy this" % _keeper, "scrip": false}
	return {"words": words, "note": "%s each" % ItemCounts.short(price), "scrip": true}

## The most that can be traded of what is picked, as the server would work it out.
func most() -> int:
	if _picked < 0:
		return 0
	var def := _grid().info(_picked)
	if tab == SELL:
		return _held(_item)
	var price := _price(def)
	if price <= 0:
		return 0
	var money := _scrip()
	var free := InventoryPanel.INVENTORY_SLOTS - carried.items.size()
	var n: int = mini(shelf.items[_picked].count, money / price)
	while n > 0:
		# Paying everything empties the purse, which frees its slot.
		var spare := free + (1 if n * price == money else 0)
		var room := spare
		if def.get("stackable", false):
			room = n if spare > 0 or _held(_item) > 0 else 0
		if room >= n:
			break
		n = room
	return n

## What one of the thing described by `def` costs or fetches on the shown page, as `shared::shop` has it.
func _price(def: Dictionary) -> int:
	if tab == SELL:
		return def.get("sell_price", 0)
	var asked: int = def.get("buy_price", 0)
	return maxi(asked, 1) * _buy_back if _buy_back > 0 else asked

func _grid() -> InventoryPanel:
	return shelf if tab == BUY else carried

## Pressing the page that is already open keeps what is picked.
func _on_turned(page: int) -> void:
	if page != _page:
		_unpick()
	_page = page
	_refresh()

func _unpick() -> void:
	stop_typing()
	_picked = -1
	_item = 0
	parts.how_many.amount = 1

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

func _trade() -> void:
	if _picked < 0 or most() <= 0:
		return
	var what := {"slot": _picked, "item": _item, "amount": quantity}
	var intent := "buy" if tab == BUY else "sell"
	chosen.emit({"kind": "panel", "run": func() -> void: _send(intent, what)})

## Bring the strip up to date with the pick, the shelf and the purse.
func _refresh() -> void:
	var grid := _grid()
	# The shelf changes under people and things get moved: follow what was picked, or let it go.
	if _picked >= 0 and grid.items.get(_picked, {}).get("item", -1) != _item:
		var found := grid.items.keys().filter(func(slot: int) -> bool: return grid.items[slot].item == _item)
		if found.is_empty():
			_unpick()
		else:
			_picked = found[0]
	shelf.selected = _picked if tab == BUY else -1
	carried.selected = _picked if tab == SELL else -1
	var picked := _picked >= 0
	var available := most()
	parts.how_many.offer(available)
	# It says how many, so that it is not mistaken for the page of the same name.
	trade_button.text = "%s %d" % [window.nodes.pages.titles[tab], quantity] if picked and available > 0 else window.nodes.pages.titles[tab]
	trade_button.disabled = available <= 0
	var def: Dictionary = grid.info(_picked) if picked else {}
	tell("shop.picked", def.name if picked else "Pick something to %s." % ("buy" if tab == BUY else "sell"),
		"name_item" if picked else "dim")
	tell("shop.examine", str(def.get("examine", "")))
	var refusal := _why_not() if picked and available <= 0 else ""
	tell("shop.refusal", refusal)
	var price := _price(def) if picked else 0
	var total := price * quantity if available > 0 else 0
	tell_price("shop.each", price, price, picked)
	tell_price("shop.total", total, total, picked and refusal.is_empty())
	var money := _scrip()
	tell_price("shop.money", money, money - total if tab == BUY else money + total)

func _why_not() -> String:
	if tab == SELL:
		return ""
	if shelf.items[_picked].count == 0:
		return "Sold out"
	return "Not enough Scrip" if _scrip() < _price(shelf.info(_picked)) else "No room in inventory"
