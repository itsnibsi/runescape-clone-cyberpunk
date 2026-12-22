extends MarginContainer
## A window made from its file in `content/ui` (`docs/design/ui-format.md`): the controls its nodes describe, laid out and
## dressed as they say. What a press, a click on a slot or a drag means is left to who shows the window: it hears the
## node's name, and `window.nodes[name]` says what the file wants. The shown page, the chosen amount and the search are
## the window's own business.

const UiTheme := preload("res://scripts/ui/ui_theme.gd")
const InventoryPanel := preload("res://scripts/ui/inventory_panel.gd")
const WornGrid := preload("res://scripts/ui/worn_grid.gd")
const AmountRow := preload("res://scripts/ui/amount_row.gd")
const CloseButton := preload("res://scripts/ui/close_button.gd")
const IconButton := preload("res://scripts/ui/widgets/icon_button.gd")
const TextField := preload("res://scripts/ui/widgets/text_field.gd")
const Pages := preload("res://scripts/ui/widgets/pages.gd")

## A button was pressed.
signal pressed(node: String)
## A left click on a filled slot, a right click on one, and an item dragged to another slot.
signal slot_clicked(node: String, slot: int)
signal slot_menu(node: String, slot: int, at: Vector2)
signal slot_moved(node: String, from: int, to: int)

## The window as `UiFiles.window` gives it.
var window: Dictionary
## Its controls by their names in the file.
var parts := {}

var _library: RefCounted
var _over_the_world: bool

## `description` is what `UiFiles.window` gives; `library` a loaded `ContentLibrary`, which knows the items.
func _init(description: Dictionary, library: RefCounted) -> void:
	window = description
	_library = library
	_over_the_world = window.place == "center"
	theme = UiTheme.theme()
	if _over_the_world:
		mouse_filter = Control.MOUSE_FILTER_STOP
	var root := _build(window.root)
	# Docked, it takes the frame's whole content area, whatever size it gives itself.
	if _over_the_world:
		_give_size(root, window.nodes[window.root], "")
	for axis: StringName in [&"size_flags_horizontal", &"size_flags_vertical"]:
		root.set(axis, Control.SIZE_FILL)
	add_child(root)
	for name_of: String in window.nodes:
		var node: Dictionary = window.nodes[name_of]
		if node.type == "slots" and not node.search.is_empty():
			parts[name_of].follow(parts[node.search])

## No click or scroll on a window over the world reaches what is behind it.
func _gui_input(event: InputEvent) -> void:
	if _over_the_world and event is InputEventMouseButton:
		accept_event()

## The items of `data` (`"bank.slots"`), as the server sent them, in every grid that shows them.
func fill(data: String, items: Array) -> void:
	for name_of: String in window.nodes:
		var node: Dictionary = window.nodes[name_of]
		if node.type == "slots" and node.bind == data:
			parts[name_of].show_items(items)

## Whether `page` is the one its tabs show.
func is_shown(page: String) -> bool:
	for name_of: String in window.nodes:
		var node: Dictionary = window.nodes[name_of]
		if node.type == "tabs" and node.pages.has(page):
			return node.pages[parts[name_of].shown] == page
	return false

func _build(name_of: String) -> Control:
	var node: Dictionary = window.nodes[name_of]
	var made: Control
	match node.type:
		"row":
			made = _stack(HBoxContainer.new(), node)
		"column":
			made = _stack(VBoxContainer.new(), node)
		"panel":
			made = PanelContainer.new()
			if not _over_the_world:  # the frame it is docked in decides what passes
				made.mouse_filter = Control.MOUSE_FILTER_PASS
			made.add_child(_stack(VBoxContainer.new(), node))
		"tabs":
			made = Pages.new(node.titles)
			for page: String in node.pages:
				made.add_page(_build(page))
		"label":
			made = Label.new()
			made.text = node.text
			made.vertical_alignment = VERTICAL_ALIGNMENT_CENTER
		"button":
			made = _button(node)
			made.pressed.connect(func() -> void: pressed.emit(name_of))
		"field":
			made = TextField.new()
			made.placeholder_text = node.text
			made.clear_button_enabled = node.clear
		"amount":
			made = AmountRow.new(node.text, node.choices)
		"slots":
			made = _slots(name_of, node)
	UiTheme.dress(made.label if node.type == "amount" else made, node.style)
	parts[name_of] = made
	return made

func _stack(box: BoxContainer, node: Dictionary) -> BoxContainer:
	box.add_theme_constant_override(&"separation", UiTheme.space(node.gap) if node.gap is String else node.gap)
	for child: String in node.children:
		var control := _build(child)
		_give_size(control, window.nodes[child], "width" if node.type == "row" else "height")
		box.add_child(control)
	return box

func _button(node: Dictionary) -> Button:
	if node.icon == "close":
		return CloseButton.new()
	if not node.icon.is_empty():
		return IconButton.new(node.icon)
	var button := Button.new()
	button.text = node.text
	button.focus_mode = Control.FOCUS_NONE
	return button

func _slots(name_of: String, node: Dictionary) -> Control:
	var grid: Control
	if node.places.is_empty():
		var bag := InventoryPanel.new(node.count, node.cell)
		bag.flush = node.flush
		bag.across = node.across
		bag.fixed = node.drag.is_empty()
		var fit := Vector2(maxi(node.across, 1), maxi(node.rows, 1))
		var bar := 0.0 if node.across > 0 and node.count <= node.across * node.rows else InventoryPanel.BAR
		bag.custom_minimum_size = fit * node.cell + Vector2(bar, 0.0)
		bag.moved.connect(func(from: int, to: int) -> void: slot_moved.emit(name_of, from, to))
		grid = bag
	else:
		grid = WornGrid.new(node.cell, node.places)
	grid.style = node.style
	grid.library = _library
	grid.clicked.connect(func(slot: int) -> void:
		if grid.items.has(slot):
			slot_clicked.emit(name_of, slot))
	grid.menu_requested.connect(func(slot: int, at: Vector2) -> void: slot_menu.emit(name_of, slot, at))
	return grid

## `along` is the direction its parent lays children out in: only there does `fill` share what is left.
func _give_size(control: Control, node: Dictionary, along: String) -> void:
	if node.type == "button" and not node.icon.is_empty():
		return  # a square, never stretched
	for axis: Array in [["width", &"size_flags_horizontal", 0], ["height", &"size_flags_vertical", 1]]:
		var wanted: Variant = node[axis[0]]
		if wanted is String:
			control.set(axis[1], Control.SIZE_EXPAND_FILL if wanted == "fill" and along == axis[0] else Control.SIZE_FILL)
			continue
		control.set(axis[1], Control.SIZE_SHRINK_BEGIN)
		control.custom_minimum_size[axis[2]] = wanted
		if axis[0] == "width" and (control is Label or control is Button):
			control.clip_text = true
			control.text_overrun_behavior = TextServer.OVERRUN_TRIM_ELLIPSIS
