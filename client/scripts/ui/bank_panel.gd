extends PanelContainer
## The bank, over the middle of the screen: the banked things on the left, and on the right the inventory or the gear,
## by tab, with a button that banks all of what the tab shows. The tab also says what a click on a banked piece of gear does: withdraw it, or put it on. It
## shows what the server sent and asks for moves through `conn`; `entries_at` gives what a click would do, left click's
## choice first, for the world's right-click menu and tooltip.

const UiTheme := preload("res://scripts/ui/ui_theme.gd")
const InventoryPanel := preload("res://scripts/ui/inventory_panel.gd")
const EquipmentPanel := preload("res://scripts/ui/equipment_panel.gd")
const AmountRow := preload("res://scripts/ui/amount_row.gd")
const CloseButton := preload("res://scripts/ui/close_button.gd")
## As `shared::inventory::BANK_SLOTS`.
const BANK_SLOTS := 240
const CELL := 40.0
const ACROSS := 12
const ROWS := 8
## Room for the scroll bar beside the grid.
const BAR := 12.0

signal menu_requested(entries: Array, at: Vector2)
## A left click: carry out this entry.
signal chosen(entry: Dictionary)

## The `GameConnection`.
var conn: Node
var picks := AmountRow.new()
var grid: InventoryPanel
var carried: InventoryPanel
var gear: EquipmentPanel
var close_button := CloseButton.new()
var title_label := Label.new()
var deposit_all := _button("Deposit all")
## Typing here fades everything in the bank whose name does not contain it. Nothing moves.
var search := LineEdit.new()
## 0 the inventory, 1 the equipment.
var tab := 0

var _tabs: Array[Button] = []

func _init(library: RefCounted) -> void:
	theme = UiTheme.theme()
	theme_type_variation = &"BoardPanel"
	visible = false
	grid = InventoryPanel.new(BANK_SLOTS)
	carried = InventoryPanel.new()
	gear = EquipmentPanel.new(48.0, false)
	for panel: Control in [grid, carried, gear]:
		panel.library = library
	grid.flush = true
	carried.flush = true
	grid.custom_minimum_size = Vector2(ACROSS * CELL + BAR, ROWS * CELL)
	gear.custom_minimum_size = Vector2(4 * CELL, 7 * CELL)
	carried.custom_minimum_size = Vector2(4 * CELL, 7 * CELL)

	var all := VBoxContainer.new()
	all.add_theme_constant_override(&"separation", UiTheme.GAP)
	add_child(all)
	title_label.text = "Bank"
	all.add_child(UiTheme.header(title_label, close_button))
	var body := HBoxContainer.new()
	body.add_theme_constant_override(&"separation", UiTheme.PAD)
	all.add_child(body)
	var left := VBoxContainer.new()
	body.add_child(left)
	search.placeholder_text = "Search the bank"
	search.clear_button_enabled = true
	search.text_changed.connect(func(_text: String) -> void: _searched())
	search.text_submitted.connect(func(_text: String) -> void: search.release_focus())
	left.add_child(search)
	grid.fade = func(slot: int) -> bool: return not matches(grid.info(slot).get("name", ""), search.text)
	left.add_child(grid)
	left.add_child(picks)
	var right := VBoxContainer.new()
	body.add_child(right)
	var tabs := HBoxContainer.new()
	tabs.alignment = BoxContainer.ALIGNMENT_CENTER
	right.add_child(tabs)
	for title_of_tab: String in ["Inventory", "Equipment"]:
		var button := _button(title_of_tab)
		button.toggle_mode = true
		button.pressed.connect(show_tab.bind(_tabs.size()))
		tabs.add_child(button)
		_tabs.append(button)
	right.add_child(carried)
	right.add_child(gear)
	deposit_all.custom_minimum_size.y = 34.0
	picks.custom_minimum_size.y = 34.0
	# Both footers sit at the bottom, whatever the rows above them come to in this font.
	for footer: Control in [picks, deposit_all]:
		footer.size_flags_vertical = Control.SIZE_EXPAND | Control.SIZE_SHRINK_END
	right.add_child(deposit_all)
	show_tab(tab)

	close_button.pressed.connect(dismiss)
	deposit_all.pressed.connect(func() -> void: conn.deposit_all(tab == 1))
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

## A click anywhere but the search box ends typing in it, or the ability and camera keys would go on typing there.
func _input(event: InputEvent) -> void:
	var click := event as InputEventMouseButton
	if click != null and click.pressed and search.has_focus() and not search.get_global_rect().has_point(click.position):
		search.release_focus()

## No click or scroll on the panel reaches the world behind it.
func _gui_input(event: InputEvent) -> void:
	if event is InputEventMouseButton:
		accept_event()

## The server says the bank is open, with this in it.
func open(items: Array) -> void:
	grid.show_items(items)
	grid.scroll_vertical = 0
	visible = true

## Whether an item called `name` is one that `query` is looking for.
static func matches(name: String, query: String) -> bool:
	var wanted := query.strip_edges()
	return wanted.is_empty() or name.containsn(wanted)

## The first match is scrolled into view.
func _searched() -> void:
	grid.refresh()
	if search.text.strip_edges().is_empty():
		return
	var first := -1
	for slot: int in grid.items:
		if (first < 0 or slot < first) and matches(grid.info(slot).get("name", ""), search.text):
			first = slot
	if first >= 0:
		@warning_ignore("integer_division")
		grid.scroll_vertical = int((first / grid.columns()) * grid.cell)

func close() -> void:
	search.clear()
	search.release_focus()
	grid.refresh()
	picks.stop_typing()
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
	var entries := picks.entries("Withdraw", _target(def), func(n: int) -> void: conn.withdraw(slot, item, n))
	if not def.actions.is_empty():  # gear: its first option is Wear or Equip
		var wear := {"kind": "panel", "verb": def.actions[0], "target": _target(def),
			"run": func() -> void: conn.bank_equip(slot, item)}
		# First, so a left click does it, on the equipment tab; else just above Examine.
		entries.insert(0 if tab == 1 else entries.size() - 2, wear)
	return entries

func _carried_entries(slot: int) -> Array:
	return picks.entries("Deposit", _target(carried.info(slot)), func(n: int) -> void: conn.deposit(slot, n))

func _worn_entries(slot: int) -> Array:
	var target := _target(gear.info(slot))
	return [{"kind": "panel", "verb": "Deposit", "target": target, "run": func() -> void: conn.deposit_worn(slot)},
		{"kind": "examine", "target": target}, {"kind": "cancel"}]

func _target(def: Dictionary) -> Dictionary:
	return {"kind": "item", "name": def.name, "examine": def.examine, "level": 0}

static func _button(text: String) -> Button:
	var button := Button.new()
	button.text = text
	button.focus_mode = Control.FOCUS_NONE
	return button
