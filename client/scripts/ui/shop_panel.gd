extends PanelContainer
## A shop, over the middle of the screen: a Buy tab with its shelf and a Sell tab with the inventory. A click picks
## something; the strip below chooses how many, shows what it costs or fetches, and trades. Right click offers quick
## amounts. It shows what the server sent and asks for trades through `conn`; `tip_at` gives the tooltip.

const UiTheme := preload("res://scripts/ui/ui_theme.gd")
const InventoryPanel := preload("res://scripts/ui/inventory_panel.gd")
const CloseButton := preload("res://scripts/ui/close_button.gd")
const ScripMark := preload("res://scripts/ui/scrip_mark.gd")
const ItemCounts := preload("res://scripts/item_counts.gd")
## As `shared::shop::SHOP_SLOTS`.
const SHOP_SLOTS := 40
const CURRENCY := "item.scrip"
const CELL := 40.0
const ACROSS := 12
## The whole shelf shows, and the inventory flows across the same width.
const ROWS := 4
## "All", as the server reads it.
const ALL := 4294967295
const BUY := 0
const SELL := 1

signal menu_requested(entries: Array, at: Vector2)
## Something to carry out: a trade.
signal chosen(entry: Dictionary)

## The `GameConnection`.
var conn: Node

var shelf: InventoryPanel
var carried: InventoryPanel
var close_button := CloseButton.new()
var title_label := Label.new()
var name_label := Label.new()
## The picked thing's examine text, so you can read what it is before paying for it.
var examine_label := Label.new()
var minus_button := _button("−")
var plus_button := _button("+")
var max_button := _button("Max")
var trade_button := _button("Buy")
## How many the trade button trades.
var quantity := 1
var tab := BUY

var _library: RefCounted
var _keeper := "The shop"
var _buy_back := 0  # above 0 at a buy-back counter: how many times the usual price it asks
var _tabs: Array[Button] = []
var _picked := -1  # the slot picked on the shown tab, or -1
var _item := 0  # and what is in it
var _amount := LineEdit.new()
var _each := _price_row("")
var _total := _price_row("Total")
var _money := _price_row("You have")
var _then := Label.new()  # what the purse would hold after the trade
var _refusal := Label.new()  # why it cannot be traded, in the total's place
var _before_total := _spacer()

func _init(library: RefCounted) -> void:
	_library = library
	theme = UiTheme.theme()
	theme_type_variation = &"BoardPanel"
	visible = false
	shelf = InventoryPanel.new(SHOP_SLOTS)
	shelf.fixed = true
	shelf.counts_all = true
	shelf.flush = true
	carried = InventoryPanel.new()
	carried.flush = true
	carried.dim = func(slot: int) -> bool: return carried.info(slot).get("sell_price", 0) <= 0
	for panel: InventoryPanel in [shelf, carried]:
		panel.library = library
	# Both grids get the same room, so the panel keeps its size from tab to tab.
	var width := ACROSS * CELL - InventoryPanel.GAP * 2.0
	shelf.custom_minimum_size = Vector2(width, ROWS * CELL)
	carried.custom_minimum_size = shelf.custom_minimum_size

	var all := VBoxContainer.new()
	all.custom_minimum_size.x = width
	all.add_theme_constant_override(&"separation", UiTheme.GAP)
	add_child(all)
	all.add_child(UiTheme.header(title_label, close_button))
	var tabs := HBoxContainer.new()
	all.add_child(tabs)
	for title_of_tab: String in ["Buy", "Sell"]:
		var button := _button(title_of_tab)
		button.toggle_mode = true
		button.custom_minimum_size.x = 64.0
		button.pressed.connect(show_tab.bind(_tabs.size()))
		tabs.add_child(button)
		_tabs.append(button)
	all.add_child(shelf)
	all.add_child(carried)
	all.add_child(HSeparator.new())

	name_label.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	name_label.clip_text = true
	all.add_child(_row([name_label, _each.row]))
	examine_label.theme_type_variation = &"Note"
	examine_label.clip_text = true
	examine_label.text_overrun_behavior = TextServer.OVERRUN_TRIM_ELLIPSIS
	examine_label.custom_minimum_size.y = 18.0
	examine_label.mouse_filter = Control.MOUSE_FILTER_PASS
	all.add_child(examine_label)
	_amount.custom_minimum_size.x = 64.0
	_amount.alignment = HORIZONTAL_ALIGNMENT_CENTER
	_amount.max_length = 10
	_amount.select_all_on_focus = true
	_amount.text_changed.connect(_on_typed)
	_amount.text_submitted.connect(func(_text: String) -> void: stop_typing())
	_amount.focus_exited.connect(_refresh)
	_amount.gui_input.connect(_on_amount_input)
	minus_button.custom_minimum_size.x = 30.0
	plus_button.custom_minimum_size.x = 30.0
	_refusal.theme_type_variation = &"Note"
	_refusal.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	_refusal.horizontal_alignment = HORIZONTAL_ALIGNMENT_RIGHT
	_refusal.add_theme_color_override(&"font_color", UiTheme.AMBER)
	all.add_child(_row([minus_button, _amount, plus_button, max_button, _before_total, _total.row, _refusal]))
	_then.mouse_filter = Control.MOUSE_FILTER_PASS
	_money.row.add_child(_then)
	trade_button.custom_minimum_size.x = 96.0
	all.add_child(_row([_money.row, _spacer(), trade_button]))

	close_button.pressed.connect(dismiss)
	minus_button.pressed.connect(func() -> void: _choose(quantity - 1))
	plus_button.pressed.connect(func() -> void: _choose(quantity + 1))
	max_button.pressed.connect(func() -> void: _choose(most()))
	trade_button.pressed.connect(_trade)
	carried.moved.connect(func(from: int, to: int) -> void:
		conn.move_item(from, to)
		_refresh())
	for pair: Array in [[shelf, _shelf_entries], [carried, _carried_entries]]:
		var panel: InventoryPanel = pair[0]
		var entries: Callable = pair[1]
		panel.clicked.connect(select)
		panel.menu_requested.connect(func(slot: int, at: Vector2) -> void:
			menu_requested.emit(entries.call(slot), at))
	show_tab(BUY)

## No click or scroll on the panel reaches the world behind it.
func _gui_input(event: InputEvent) -> void:
	if event is InputEventMouseButton:
		accept_event()
		if event.pressed:
			stop_typing()

## The server says shop `id` is open, with this on its shelf.
func open(id: int, items: Array) -> void:
	var def: Dictionary = _library.shop(id) if _library != null else {}
	title_label.text = def.get("name", "Shop")
	_keeper = def.get("keeper", "")
	_buy_back = def.get("buy_back", 0)
	_tabs[SELL].visible = _buy_back == 0
	if _keeper.is_empty():
		_keeper = "The shop"
	shelf.show_items(items)
	shelf.scroll_vertical = 0
	visible = true
	show_tab(BUY)

func show_shelf(items: Array) -> void:
	shelf.show_items(items)
	_refresh()

func show_carried(items: Array) -> void:
	carried.show_items(items)
	_refresh()

func close() -> void:
	stop_typing()
	visible = false

## Closed by the player, so the server is told.
func dismiss() -> void:
	close()
	conn.shop_close()

## What one of the thing described by `def` costs or fetches on the shown tab, as `shared::shop` has it.
func _price(def: Dictionary) -> int:
	if tab == SELL:
		return def.get("sell_price", 0)
	var asked: int = def.get("buy_price", 0)
	return maxi(asked, 1) * _buy_back if _buy_back > 0 else asked

func show_tab(index: int) -> void:
	tab = index
	shelf.visible = tab == BUY
	carried.visible = tab == SELL
	for i in _tabs.size():
		_tabs[i].set_pressed_no_signal(i == index)
	trade_button.text = _tabs[index].text
	_unpick()
	_refresh()

func tab_button(index: int) -> Button:
	return _tabs[index]

func title() -> String:
	return title_label.text

func total_text() -> String:
	return _words(_total) if _total.row.visible else ""

func money_text() -> String:
	return ("%s %s" % [_words(_money), _then.text]).strip_edges()

func refusal_text() -> String:
	return _refusal.text if _refusal.visible else ""

func typing() -> bool:
	return _amount.has_focus()

func stop_typing() -> void:
	if _amount.is_inside_tree():
		_amount.release_focus()

## Pick what is in a slot of the shown tab. What the shop will not buy cannot be picked.
func select(slot: int) -> void:
	var grid := _grid()
	if not grid.items.has(slot) or (tab == SELL and carried.is_dimmed(slot)):
		return
	stop_typing()
	var item: int = grid.items[slot].item
	if item != _item:
		quantity = 1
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

func _grid() -> InventoryPanel:
	return shelf if tab == BUY else carried

func _unpick() -> void:
	stop_typing()
	_picked = -1
	_item = 0
	quantity = 1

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

func _choose(wanted: int) -> void:
	quantity = clampi(wanted, 1, maxi(most(), 1))
	stop_typing()
	_refresh()

func _on_typed(text: String) -> void:
	var wanted := text.to_int() if text.is_valid_int() else 0
	quantity = clampi(wanted, 1, maxi(most(), 1))
	if wanted > quantity:
		_amount.text = str(quantity)
		_amount.caret_column = _amount.text.length()
	_refresh()

func _on_amount_input(event: InputEvent) -> void:
	if event is InputEventKey and event.pressed and event.keycode == KEY_ESCAPE:
		_amount.accept_event()
		stop_typing()

func _trade() -> void:
	if _picked < 0 or most() <= 0:
		return
	var slot := _picked
	var item := _item
	var n := quantity
	var buying := tab == BUY
	chosen.emit({"kind": "panel", "run": func() -> void:
		if buying:
			conn.buy(slot, item, n)
		else:
			conn.sell(slot, item, n)})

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
	quantity = clampi(quantity, 1, maxi(available, 1))
	if not _amount.has_focus():
		_amount.text = str(quantity)
	var price: int = _price(grid.info(_picked)) if picked else 0
	var total := price * quantity if picked and available > 0 else 0
	name_label.text = grid.info(_picked).name if picked else "Pick something to %s." % ("buy" if tab == BUY else "sell")
	name_label.add_theme_color_override(&"font_color", UiTheme.NAME_ITEM if picked else UiTheme.DIM)
	examine_label.text = str(grid.info(_picked).get("examine", "")) if picked else ""
	examine_label.tooltip_text = examine_label.text
	_each.row.visible = picked
	_each.value.text = "%s each" % ItemCounts.short(price)
	_refusal.text = _why_not() if picked and available <= 0 else ""
	_refusal.visible = not _refusal.text.is_empty()
	_total.row.visible = picked and not _refusal.visible
	_before_total.visible = not _refusal.visible  # the words need its room
	_total.value.text = ItemCounts.short(total)
	_total.value.tooltip_text = ItemCounts.grouped(total)
	var money := _scrip()
	var after := money - total if tab == BUY else money + total
	var now := ItemCounts.short(money)
	var then := ItemCounts.short(after)
	# A trade too small to change the short form would read "150K → 150K".
	_money.value.text = now
	_then.text = "" if then == now else "→ " + then
	_then.visible = not _then.text.is_empty()
	for shown: Array in [[_each.value, price], [_total.value, total], [_money.value, money], [_then, after]]:
		shown[0].add_theme_color_override(&"font_color", ItemCounts.color(shown[1]))
	_money.value.tooltip_text = ItemCounts.grouped(money)
	if after != money:
		_money.value.tooltip_text += " → " + ItemCounts.grouped(after)
	for control: Button in [minus_button, plus_button, max_button, trade_button]:
		control.disabled = not picked or available <= 0
	_amount.editable = picked and available > 0

func _why_not() -> String:
	if tab == SELL:
		return ""
	if shelf.items[_picked].count == 0:
		return "Sold out"
	return "Not enough Scrip" if _scrip() < _price(shelf.info(_picked)) else "No room in inventory"

## The right-click menu: quick amounts, a typed one and Examine.
func _quick(verb: String, slot: int, trade: Callable) -> Array:
	var target := _target(_grid().info(slot))
	var list := []
	for n: int in [1, 5, 10, ALL]:
		list.append({"kind": "panel", "target": target, "run": trade.bind(n),
			"verb": "%s %s" % [verb, "All" if n == ALL else str(n)]})
	list.append({"kind": "panel", "verb": verb + " X…", "target": target, "run": func() -> void:
		select(slot)
		_amount.grab_focus()
		_amount.edit()})
	return list

func _shelf_entries(slot: int) -> Array:
	# The item is noted now: the shelf changes under people, so the slot may hold something else later.
	var item: int = shelf.items[slot].item
	var list := _quick("Buy", slot, func(n: int) -> void: conn.buy(slot, item, n))
	return list + _closing(shelf.info(slot))

func _carried_entries(slot: int) -> Array:
	var item: int = carried.items[slot].item
	if carried.is_dimmed(slot):
		return _closing(carried.info(slot))
	return _quick("Sell", slot, func(n: int) -> void: conn.sell(slot, item, n)) + _closing(carried.info(slot))

func _closing(def: Dictionary) -> Array:
	return [{"kind": "examine", "target": _target(def)}, {"kind": "cancel"}]

func _target(def: Dictionary) -> Dictionary:
	return {"kind": "item", "name": def.name, "examine": def.examine, "level": 0}

static func _button(text: String) -> Button:
	var button := Button.new()
	button.text = text
	button.focus_mode = Control.FOCUS_NONE
	return button

static func _row(parts: Array) -> HBoxContainer:
	var row := HBoxContainer.new()
	row.custom_minimum_size.y = 32.0
	for part: Control in parts:
		row.add_child(part)
	return row

static func _spacer() -> Control:
	var gap := Control.new()
	gap.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	return gap

## `{row, label, value}`: words, the Scrip mark and a number.
static func _price_row(words: String) -> Dictionary:
	var row := HBoxContainer.new()
	var label := Label.new()
	label.text = words
	label.visible = not words.is_empty()
	label.add_theme_color_override(&"font_color", UiTheme.DIM)
	var value := Label.new()
	value.mouse_filter = Control.MOUSE_FILTER_PASS  # hovering gives the exact figure
	row.add_child(label)
	row.add_child(ScripMark.new())
	row.add_child(value)
	return {"row": row, "label": label, "value": value}

static func _words(price: Dictionary) -> String:
	return ("%s %s" % [price.label.text, price.value.text]).strip_edges()
