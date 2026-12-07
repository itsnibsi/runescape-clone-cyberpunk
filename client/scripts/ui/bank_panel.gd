extends PanelContainer
## The bank, over the middle of the screen: the banked things on the left, and on the right the inventory or the gear,
## by tab. The tab also says what a click on a banked piece of gear does: withdraw it, or put it on. It
## shows what the server sent and asks for moves through `conn`; `entries_at` gives what a click would do, left click's
## choice first, for the world's right-click menu and tooltip.

const UiTheme := preload("res://scripts/ui/ui_theme.gd")
const InventoryPanel := preload("res://scripts/ui/inventory_panel.gd")
const EquipmentPanel := preload("res://scripts/ui/equipment_panel.gd")
## As `shared::inventory::BANK_SLOTS`.
const BANK_SLOTS := 240
## "All", as the server reads it.
const ALL := 4294967295
const AMOUNTS := [1, 5, 10, ALL]
const CELL := 40.0
const ACROSS := 8
const ROWS := 11
## Room for the scroll bar beside the grid.
const BAR := 12.0

signal menu_requested(entries: Array, at: Vector2)
## A left click: carry out this entry.
signal chosen(entry: Dictionary)

## The `GameConnection`.
var conn: Node
## What a left click moves.
var amount := 1

var grid: InventoryPanel
var carried: InventoryPanel
var gear: EquipmentPanel
var close_button := _button("×")
var deposit_inventory := _button("Deposit inventory")
var deposit_worn := _button("Deposit worn")
## 0 the inventory, 1 the equipment.
var tab := 0

var _amounts := {}  # amount -> Button
var _tabs: Array[Button] = []
var _typed := LineEdit.new()
var _typed_for := Callable()

func _init(library: RefCounted) -> void:
	theme = UiTheme.theme()
	visible = false
	grid = InventoryPanel.new(BANK_SLOTS)
	carried = InventoryPanel.new()
	gear = EquipmentPanel.new(48.0, false)
	for panel: Control in [grid, carried, gear]:
		panel.library = library
	grid.custom_minimum_size = Vector2(ACROSS * CELL + BAR, ROWS * CELL)
	gear.custom_minimum_size = Vector2(4 * CELL, 7 * CELL)
	carried.custom_minimum_size = Vector2(4 * CELL, 7 * CELL)

	var all := VBoxContainer.new()
	add_child(all)
	var head := HBoxContainer.new()
	all.add_child(head)
	var title := Label.new()
	title.text = "Bank"
	title.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	head.add_child(title)
	head.add_child(close_button)
	var body := HBoxContainer.new()
	body.add_theme_constant_override(&"separation", 12)
	all.add_child(body)
	var left := VBoxContainer.new()
	body.add_child(left)
	left.add_child(grid)
	var picks := HBoxContainer.new()
	left.add_child(picks)
	var label := Label.new()
	label.text = "Amount"
	picks.add_child(label)
	for n: int in AMOUNTS:
		var pick := _button(_word(n))
		pick.toggle_mode = true
		pick.custom_minimum_size.x = 38.0
		pick.pressed.connect(_pick.bind(n))
		picks.add_child(pick)
		_amounts[n] = pick
	_typed.placeholder_text = "How many?"
	_typed.max_length = 10
	_typed.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	_typed.visible = false
	_typed.text_submitted.connect(_on_typed)
	_typed.gui_input.connect(_on_typed_input)
	picks.add_child(_typed)
	var buttons := HBoxContainer.new()
	buttons.alignment = BoxContainer.ALIGNMENT_END
	left.add_child(buttons)
	buttons.add_child(deposit_inventory)
	buttons.add_child(deposit_worn)
	var right := VBoxContainer.new()
	body.add_child(right)
	var tabs := HBoxContainer.new()
	tabs.alignment = BoxContainer.ALIGNMENT_CENTER
	right.add_child(tabs)
	for title_of_tab: String in ["Inventory", "Equipment"]:
		var button := _button(title_of_tab)
		button.toggle_mode = true
		button.add_theme_font_size_override(&"font_size", 12)
		button.pressed.connect(show_tab.bind(_tabs.size()))
		tabs.add_child(button)
		_tabs.append(button)
	right.add_child(carried)
	right.add_child(gear)
	show_tab(tab)
	_pick(amount)

	close_button.pressed.connect(dismiss)
	deposit_inventory.pressed.connect(func() -> void: conn.deposit_all(false))
	deposit_worn.pressed.connect(func() -> void: conn.deposit_all(true))
	grid.moved.connect(func(from: int, to: int) -> void:
		# The panel shows the move already, so the item to name is the one now at `to`.
		conn.bank_move(from, to, grid.items[to].item))
	carried.moved.connect(func(from: int, to: int) -> void: conn.move_item(from, to))
	for pair: Array in [[grid, _banked_entries], [carried, _carried_entries], [gear, _worn_entries]]:
		var panel: Control = pair[0]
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

## The server says the bank is open, with this in it.
func open(items: Array) -> void:
	grid.show_items(items)
	grid.scroll_vertical = 0
	visible = true

func close() -> void:
	stop_typing()
	visible = false

## Closed by the player, so the server is told.
func dismiss() -> void:
	close()
	conn.bank_close()

func show_tab(index: int) -> void:
	tab = index
	carried.visible = index == 0
	gear.visible = index == 1
	for i in _tabs.size():
		_tabs[i].set_pressed_no_signal(i == index)

func tab_button(index: int) -> Button:
	return _tabs[index]

func amount_button(n: int) -> Button:
	return _amounts[n]

func typing() -> bool:
	return _typed.visible

func stop_typing() -> void:
	_typed.release_focus()
	_typed.visible = false

## What can be done with the item at a screen point, or nothing.
func entries_at(point: Vector2) -> Array:
	for pair: Array in [[grid, _banked_entries], [carried, _carried_entries], [gear, _worn_entries]]:
		if not pair[0].is_visible_in_tree():
			continue
		var slot: int = pair[0].slot_under(point)
		if pair[0].items.has(slot) and not pair[0].dragging():
			return pair[1].call(slot)
	return []

func _banked_entries(slot: int) -> Array:
	# The item is noted now: the bank closes up, so the slot may hold something else by the time this is chosen.
	var item: int = grid.items[slot].item
	var def := grid.info(slot)
	var entries := _amount_entries("Withdraw", def, func(n: int) -> void: conn.withdraw(slot, item, n))
	if not def.actions.is_empty():  # gear: its first option is Wear or Equip
		var wear := {"kind": "bank", "verb": def.actions[0], "target": _target(def),
			"run": func() -> void: conn.bank_equip(slot, item)}
		# First, so a left click does it, on the equipment tab; else just above Examine.
		entries.insert(0 if tab == 1 else entries.size() - 2, wear)
	return entries

func _carried_entries(slot: int) -> Array:
	return _amount_entries("Deposit", carried.info(slot), func(n: int) -> void: conn.deposit(slot, n))

func _worn_entries(slot: int) -> Array:
	var target := _target(gear.info(slot))
	return [{"kind": "bank", "verb": "Deposit", "target": target, "run": func() -> void: conn.deposit_worn(slot)},
		{"kind": "examine", "target": target}, {"kind": "cancel"}]

## The chosen amount first, then the rest, then a typed one.
func _amount_entries(verb: String, def: Dictionary, move: Callable) -> Array:
	var target := _target(def)
	var entries := []
	for n: int in [amount] + AMOUNTS.filter(func(other: int) -> bool: return other != amount):
		entries.append({"kind": "bank", "verb": "%s %s" % [verb, _word(n)], "target": target, "run": move.bind(n)})
	entries.append({"kind": "bank", "verb": verb + " X…", "target": target, "run": _ask.bind(move)})
	entries.append({"kind": "examine", "target": target})
	entries.append({"kind": "cancel"})
	return entries

func _target(def: Dictionary) -> Dictionary:
	return {"kind": "item", "name": def.name, "examine": def.examine, "level": 0}

func _ask(move: Callable) -> void:
	_typed_for = move
	_typed.text = ""
	_typed.visible = true
	_typed.grab_focus()

func _on_typed(text: String) -> void:
	var wanted := text.strip_edges()
	stop_typing()
	if wanted.is_valid_int() and wanted.to_int() > 0:
		_typed_for.call(mini(wanted.to_int(), ALL))

func _on_typed_input(event: InputEvent) -> void:
	if event is InputEventKey and event.pressed and event.keycode == KEY_ESCAPE:
		_typed.accept_event()
		stop_typing()

func _pick(n: int) -> void:
	amount = n
	for other: int in _amounts:
		_amounts[other].set_pressed_no_signal(other == n)

static func _word(n: int) -> String:
	return "All" if n == ALL else str(n)

static func _button(text: String) -> Button:
	var button := Button.new()
	button.text = text
	button.focus_mode = Control.FOCUS_NONE
	return button
