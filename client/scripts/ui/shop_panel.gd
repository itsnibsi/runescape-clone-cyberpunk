extends PanelContainer
## A shop, over the middle of the screen: its shelf on the left and the inventory on the right. A left click on the shelf
## buys, on the inventory sells. It shows what the server sent and asks for trades through `conn`; `entries_at` gives
## what a click would do, left click's choice first, each with its price as `note` for the tooltip.

const UiTheme := preload("res://scripts/ui/ui_theme.gd")
const InventoryPanel := preload("res://scripts/ui/inventory_panel.gd")
const AmountRow := preload("res://scripts/ui/amount_row.gd")
const CloseButton := preload("res://scripts/ui/close_button.gd")
## As `shared::shop::SHOP_SLOTS`.
const SHOP_SLOTS := 40
const CURRENCY := "item.scrip"
const CELL := 40.0
const ACROSS := 8
const ROWS := 5
## Room for the scroll bar beside the grid.
const BAR := 12.0

signal menu_requested(entries: Array, at: Vector2)
## A left click: carry out this entry.
signal chosen(entry: Dictionary)

## The `GameConnection`.
var conn: Node

var shelf: InventoryPanel
var carried: InventoryPanel
var picks := AmountRow.new()
var close_button := CloseButton.new()

var _library: RefCounted
var _title := Label.new()
var _money := Label.new()

func _init(library: RefCounted) -> void:
	_library = library
	theme = UiTheme.theme()
	theme_type_variation = &"BoardPanel"
	visible = false
	shelf = InventoryPanel.new(SHOP_SLOTS)
	shelf.fixed = true
	shelf.counts_all = true
	carried = InventoryPanel.new()
	for panel: InventoryPanel in [shelf, carried]:
		panel.library = library
		panel.flush = true
	shelf.custom_minimum_size = Vector2(ACROSS * CELL + BAR, ROWS * CELL)
	carried.custom_minimum_size = Vector2(4 * CELL, 7 * CELL)

	var all := VBoxContainer.new()
	add_child(all)
	var head := HBoxContainer.new()
	all.add_child(head)
	_title.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	head.add_child(_title)
	head.add_child(close_button)
	var body := HBoxContainer.new()
	body.add_theme_constant_override(&"separation", 12)
	all.add_child(body)
	var left := VBoxContainer.new()
	body.add_child(left)
	left.add_child(shelf)
	left.add_child(picks)
	_money.add_theme_color_override(&"font_color", InventoryPanel.COUNT_COLOR)
	left.add_child(_money)
	body.add_child(carried)

	close_button.pressed.connect(dismiss)
	carried.moved.connect(func(from: int, to: int) -> void: conn.move_item(from, to))
	for pair: Array in [[shelf, _shelf_entries], [carried, _carried_entries]]:
		var panel: InventoryPanel = pair[0]
		var entries: Callable = pair[1]
		panel.clicked.connect(func(slot: int) -> void:
			if panel.items.has(slot):
				chosen.emit(entries.call(slot)[0]))
		panel.menu_requested.connect(func(slot: int, at: Vector2) -> void:
			menu_requested.emit(entries.call(slot), at))

## No click or scroll on the panel reaches the world behind it.
func _gui_input(event: InputEvent) -> void:
	if event is InputEventMouseButton:
		accept_event()

## The server says shop `id` is open, with this on its shelf.
func open(id: int, items: Array) -> void:
	_title.text = _library.shop(id).get("name", "Shop") if _library != null else "Shop"
	shelf.show_items(items)
	shelf.scroll_vertical = 0
	_count_money()
	visible = true

func show_carried(items: Array) -> void:
	carried.show_items(items)
	_count_money()

func close() -> void:
	picks.stop_typing()
	visible = false

## Closed by the player, so the server is told.
func dismiss() -> void:
	close()
	conn.shop_close()

func title() -> String:
	return _title.text

func money_text() -> String:
	return _money.text

## What can be done with the item at a screen point, or nothing.
func entries_at(point: Vector2) -> Array:
	for pair: Array in [[shelf, _shelf_entries], [carried, _carried_entries]]:
		var slot: int = pair[0].slot_under(point)
		if pair[0].items.has(slot) and not pair[0].dragging():
			return pair[1].call(slot)
	return []

func _shelf_entries(slot: int) -> Array:
	# The item is noted now: the shelf changes under people, so the slot may hold something else later.
	var item: int = shelf.items[slot].item
	var def := shelf.info(slot)
	var entries := picks.entries("Buy", _target(def), func(n: int) -> void: conn.buy(slot, item, n))
	entries[0].note = "%d Scrip each" % def.get("buy_price", 0)
	return entries

func _carried_entries(slot: int) -> Array:
	var item: int = carried.items[slot].item
	var def := carried.info(slot)
	var entries := picks.entries("Sell", _target(def), func(n: int) -> void: conn.sell(slot, item, n))
	var pays: int = def.get("sell_price", 0)
	entries[0].note = "%d Scrip each" % pays if pays > 0 else "no sale"
	return entries

func _target(def: Dictionary) -> Dictionary:
	return {"kind": "item", "name": def.name, "examine": def.examine, "level": 0}

func _count_money() -> void:
	var total := 0
	for slot: int in carried.items:
		if carried.info(slot).key == CURRENCY:
			total += carried.items[slot].count
	_money.text = "Scrip: %d" % total
