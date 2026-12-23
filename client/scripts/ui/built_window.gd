extends MarginContainer
## A window made from its file in `content/ui` (`docs/design/ui-format.md`): the controls its nodes describe, laid out and
## dressed as they say. Its buttons, drags and menus ask through `conn` for what the file names; `entries_at` gives what a
## click would do, left click's choice first, for the world's right-click menu and tooltip.

const UiTheme := preload("res://scripts/ui/ui_theme.gd")
const InventoryPanel := preload("res://scripts/ui/inventory_panel.gd")
const WornGrid := preload("res://scripts/ui/worn_grid.gd")
const AmountRow := preload("res://scripts/ui/amount_row.gd")
const CloseButton := preload("res://scripts/ui/close_button.gd")
const IconButton := preload("res://scripts/ui/widgets/icon_button.gd")
const TextField := preload("res://scripts/ui/widgets/text_field.gd")
const Pages := preload("res://scripts/ui/widgets/pages.gd")
const Price := preload("res://scripts/ui/widgets/price.gd")
const Quantity := preload("res://scripts/ui/widgets/quantity.gd")
const SkillIcon := preload("res://scripts/ui/skill_icon.gd")
const Line := preload("res://scripts/ui/widgets/line.gd")
const Choice := preload("res://scripts/ui/widgets/choice.gd")
const Dropdown := preload("res://scripts/ui/widgets/dropdown.gd")
const Cycle := preload("res://scripts/ui/widgets/cycle.gd")
const ToldLabel := preload("res://scripts/ui/widgets/told_label.gd")
const PICTURES := {"health": "Constitution", "total": "Total"}  # as `SkillIcon` knows them
const WITH_A_HAND := ["back"]  # what a button does that shows the hand over it
const NOT_TOLD := ["slots", "list", "choice", "dropdown", "cycle"]  # what the game fills or sets by itself, not with words
const ALIGN := {"start": 0, "center": 1, "end": 2}  # as `BoxContainer.AlignmentMode` and `HorizontalAlignment` count

signal menu_requested(entries: Array, at: Vector2)
## A left click: carry out this entry.
signal chosen(entry: Dictionary)

## Something is about to be asked of the server.
signal asking(intent: String)

## A button was pressed for something only this window's own code can do (`do = "trade"`).
signal acted(action: String)

## Made again from its files: `parts` are new controls.
signal rebuilt

const GROUP := &"built_windows"

## The `GameConnection`.
var conn: Node
## The nodes the code asks for by name, each with its type: a file without them is not taken up.
var needs := {}
## `func(node, slot) -> bool`: has the first say on a left click on a slot, filled or not, and answers whether it dealt with
## it, as when something is being used on something else.
var first_say := Callable()
## The window as `UiFiles.window` gives it.
var window: Dictionary
## Its controls by their names in the file.
var parts := {}

var _id: String
var _files: RefCounted
var _library: RefCounted
var _over_the_world: bool
var _items := {}  # data name -> the last items filled in
var _told := {}  # data name -> what to call on each node that shows it

## `id` names a window in `files`; `library` is a loaded `ContentLibrary`, which knows the items.
func _init(id: String, library: RefCounted, files := UiTheme.files) -> void:
	_id = id
	_files = files
	_library = library
	theme = UiTheme.theme()
	if files == UiTheme.files:  # not a sampler or a test with files of its own
		add_to_group(GROUP)
	_make()

func id() -> String:
	return _id

func _make() -> void:
	window = _files.window(_id)
	parts = {}
	_over_the_world = window.place == "center"
	mouse_filter = Control.MOUSE_FILTER_STOP if _over_the_world else Control.MOUSE_FILTER_PASS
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
		if event.pressed:
			for part: Control in parts.values():
				if part is Quantity:
					part.stop_typing()

## The items of `data` (`"bank.slots"`), as the server sent them, in every grid that shows them.
func fill(data: String, items: Array) -> void:
	_items[data] = items
	for name_of: String in window.nodes:
		var node: Dictionary = window.nodes[name_of]
		if node.type == "slots" and node.bind == data:
			parts[name_of].show_items(items)

## The words of `data` (`"shop.name"`), in every label that shows them; `ink` is a colour of the theme, if not the style's.
func tell(data: String, words: String, ink := "") -> void:
	_told[data] = func(shown: Control, node: Dictionary) -> void:
		var part: Label = shown.figure if shown is Line else shown
		part.text = words
		part.visible = not (node.hides and words.is_empty())
		if ink.is_empty():
			part.remove_theme_color_override(&"font_color")
		else:
			part.add_theme_color_override(&"font_color", UiTheme.color(ink))
	_pass_on(data)

## The Scrip of `data` in every price that shows it, and what it is about to become. `known` is whether there is one.
func tell_price(data: String, count: int, after: int, known := true) -> void:
	_told[data] = func(part: Control, node: Dictionary) -> void:
		part.show_price(count, after)
		part.visible = known or not node.hides
	_pass_on(data)

func _pass_on(data: String) -> void:
	for name_of: String in window.nodes:
		if window.nodes[name_of].type not in NOT_TOLD and window.nodes[name_of].get("bind", "") == data:
			_told[data].call(parts[name_of], window.nodes[name_of])

## The rows of `data` (`"skills.tiles"`), in the list that shows them. A row that is a panel gets the list's style. They go
## with the list when the window is made again, so give them anew on `rebuilt`.
func fill_list(data: String, rows: Array) -> void:
	for name_of: String in window.nodes:
		var node: Dictionary = window.nodes[name_of]
		if node.type != "list" or node.bind != data:
			continue
		for old: Node in parts[name_of].get_children():
			parts[name_of].remove_child(old)
			old.queue_free()
		for row: Control in rows:
			if row is PanelContainer and node.style != "card":  # which it is already
				row.add_theme_stylebox_override(&"panel", UiTheme.style_box(node.style))
			parts[name_of].add_child(row)
		return

## What the first part on show for `data` reads, or "".
func shown_text(data: String) -> String:
	for name_of: String in window.nodes:
		var part: Control = parts[name_of]
		if window.nodes[name_of].get("bind", "") == data and part.visible:
			return part.text() if part is Price else (part.figure if part is Line else part).text
	return ""

## Every window again, after `UiTheme` took up new files or another look. Returns what is wrong; that window stays as it was.
static func reload_all(tree: SceneTree) -> String:
	var wrong := PackedStringArray()
	for one: Node in tree.get_nodes_in_group(GROUP):
		var said: String = one.reload(UiTheme.files)
		if not said.is_empty():
			wrong.append(said)
	return "\n".join(wrong)

## Make it again from `files`, with the page, the amount, the search and the scrolling as they are, by the nodes' names. A
## drag or a number being typed is dropped.
func reload(files: RefCounted) -> String:
	var fresh: Dictionary = files.window(_id)
	if fresh.is_empty():
		return "The window `%s` is gone; the old one stays." % _id
	for name_of: String in needs:
		if fresh.nodes.get(name_of, {}).get("type") != needs[name_of]:
			return "The window `%s` needs `%s`, of the type `%s`; the old one stays." % [_id, name_of, needs[name_of]]
	var kept := {}
	for name_of: String in parts:
		var part: Control = parts[name_of]
		if part is Pages:
			kept[name_of] = part.shown
		elif part is AmountRow or part is Quantity:
			kept[name_of] = part.amount
		elif part is Choice or part is Dropdown or part is Cycle:
			kept[name_of] = part.picked
		elif part is TextField:
			kept[name_of] = part.text
		elif part is ScrollContainer:
			kept[name_of] = part.scroll_vertical
	_files = files
	for child in get_children():
		remove_child(child)
		child.queue_free()
	_make()
	for data: String in _items:
		fill(data, _items[data])
	for data: String in _told:
		_pass_on(data)
	for name_of: String in kept:
		var part: Control = parts.get(name_of)
		if part is Pages and kept[name_of] is int and kept[name_of] < window.nodes[name_of].pages.size():
			part.show_page(kept[name_of])
		elif part is AmountRow and kept[name_of] is int and window.nodes[name_of].choices.has(kept[name_of]):
			part.pick(kept[name_of])
		elif part is Quantity and kept[name_of] is int:
			part.amount = kept[name_of]
		elif (part is Choice or part is Dropdown or part is Cycle) and kept[name_of] is int:
			part.show_pick(kept[name_of])
		elif part is TextField and kept[name_of] is String:
			part.text = kept[name_of]
	if _over_the_world:
		reset_size()
	rebuilt.emit()
	_scroll_back(kept)
	return ""

## The slots can only be scrolled once they have been laid out.
func _scroll_back(kept: Dictionary) -> void:
	for i in 2:
		await get_tree().process_frame
	for name_of: String in kept:
		if parts.get(name_of) is ScrollContainer and kept[name_of] is int:
			parts[name_of].scroll_vertical = kept[name_of]

## Whether `page` is the one its tabs show.
func is_shown(page: String) -> bool:
	for name_of: String in window.nodes:
		var node: Dictionary = window.nodes[name_of]
		if node.type == "tabs" and node.pages.has(page):
			return node.pages[parts[name_of].shown] == page
	return false

## Out of sight, with nothing half typed or searched for.
func close() -> void:
	for part: Control in parts.values():
		if part is TextField:
			part.clear()
			part.release_focus()
		elif part is AmountRow or part is Quantity:
			part.stop_typing()
		elif part is InventoryPanel:
			part.refresh()
	visible = false

## Closed by the player, so the server is told.
func dismiss() -> void:
	close()
	if _over_the_world:
		_send(window.on_close, {})

## What can be done with the item at a screen point, or nothing.
func entries_at(point: Vector2) -> Array:
	for name_of: String in window.nodes:
		if window.nodes[name_of].type != "slots" or not parts[name_of].is_visible_in_tree():
			continue
		var grid_there: Control = parts[name_of]
		var slot: int = grid_there.slot_under(point)
		if grid_there.items.has(slot) and not grid_there.dragging():
			return entries(name_of, slot)
	return []

## What the slots `name_of` offer for the item in `slot`. It is noted now: the bank closes up, so the slot may hold
## something else by the time one is chosen.
func entries(name_of: String, slot: int) -> Array:
	var grid_there: Control = parts[name_of]
	var def: Dictionary = grid_there.info(slot)
	var target := {"kind": "item", "name": def.name, "examine": def.examine, "level": 0, "slot": slot}
	var amounts := {}
	var shown := PackedStringArray()
	for other: String in window.nodes:
		if parts[other] is AmountRow:
			amounts[other] = parts[other].amount
		elif parts[other] is Pages:
			shown.append(window.nodes[other].pages[parts[other].shown])
	var asked := {"slot": slot, "item": grid_there.items[slot].item, "actions": PackedStringArray(def.actions),
		"wearable": def.get("wear_slot", -1) >= 0, "sellable": def.get("sell_price", 0) > 0, "amounts": amounts, "shown": shown}
	var list := []
	for offer: Dictionary in _files.menu(_id, name_of, asked):
		if not offer.do.is_empty():
			list.append({"kind": offer.do} if offer.do == "cancel" else {"kind": offer.do, "target": target})
			continue
		var ask := func(amount := 0) -> void:
			_send(offer.intent, offer.args if offer.typed_in.is_empty() else offer.args.merged({"amount": amount}))
		var run := ask
		if not offer.typed_in.is_empty():
			var typed: Control = parts[offer.typed_in]
			run = _pick_and_type.bind(name_of, slot, typed) if typed is Quantity else typed.ask.bind(ask)
		list.append({"kind": "panel", "verb": offer.verb, "target": target, "run": run})
	return list

## A `quantity` is for what is picked, and says itself what the number comes to: typing one sends nothing yet.
func _pick_and_type(name_of: String, slot: int, typed: Control) -> void:
	if first_say.is_valid():
		first_say.call(name_of, slot)
	typed.ask()

func _send(intent: String, args: Dictionary) -> void:
	asking.emit(intent)
	conn.send_intent(intent, args)

func _pressed(node: Dictionary) -> void:
	if node.do == "close":
		dismiss()
	elif not node.do.is_empty():
		acted.emit(node.do)
	else:
		_send(node.intent, {} if node.worn_when_shown.is_empty() else {"worn": is_shown(node.worn_when_shown)})

## The grid shows the move already, so the item to name is the one now at `to`.
func _moved(name_of: String, from: int, to: int) -> void:
	_send(window.nodes[name_of].drag, {"from": from, "to": to, "item": parts[name_of].items[to].item})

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
		"scroll":
			made = ScrollContainer.new()
			made.horizontal_scroll_mode = ScrollContainer.SCROLL_MODE_DISABLED
			made.add_theme_stylebox_override(&"panel", UiTheme.style_box(node.style))  # a theme of its own would reach those inside
			if not _over_the_world:
				made.mouse_filter = Control.MOUSE_FILTER_PASS
			var inside := _stack(VBoxContainer.new(), node)
			inside.size_flags_horizontal = Control.SIZE_EXPAND_FILL
			made.add_child(inside)
		"tabs":
			made = Pages.new(node.titles, ALIGN[node.align], _gap(node), node.title_width)
			for page: String in node.pages:
				var control := _build(page)
				_give_size(control, window.nodes[page], "")
				made.add_page(control)
		"label":
			made = Label.new() if node.bind.is_empty() else ToldLabel.new(node.whole)
			made.text = node.text
			made.horizontal_alignment = ALIGN[node.align]
			made.vertical_alignment = VERTICAL_ALIGNMENT_CENTER
		"button":
			made = _button(node)
			made.pressed.connect(_pressed.bind(node))
		"field":
			made = TextField.new()
			made.placeholder_text = node.text
			made.clear_button_enabled = node.clear
		"amount":
			made = AmountRow.new(node.text, node.choices)
		"list":
			if node.across > 1:
				made = GridContainer.new()
				made.columns = node.across
				made.add_theme_constant_override(&"h_separation", _gap(node))
				made.add_theme_constant_override(&"v_separation", _gap(node))
			else:
				made = VBoxContainer.new()
				made.add_theme_constant_override(&"separation", _gap(node))
		"picture":
			made = SkillIcon.new(PICTURES[node.picture])
			made.color = UiTheme.ink(node.style)
		"line":
			made = Line.new(node.text, node.wraps)
			UiTheme.dress(made.figure, node.style + "_figure")
		"choice":
			made = Choice.new(node.titles, node.tips, node.across, _gap(node))
			for i: int in node.titles.size():
				UiTheme.dress(made.button(i), node.style)
		"dropdown":
			made = Dropdown.new(node.titles)
		"cycle":
			made = Cycle.new(node.titles, node.tips)
		"separator":
			made = HSeparator.new()
		"price":
			made = Price.new(node.text, node.unit)
		"quantity":
			made = Quantity.new(node.text)
		"slots":
			made = _slots(name_of, node)
	var written: Control = made
	match node.type:
		"amount":
			written = made.label
		"price", "line":
			written = made.words
		"quantity":
			written = made.box
	UiTheme.dress(written, node.style)
	if not node.tip.is_empty():
		made.tooltip_text = node.tip
	parts[name_of] = made
	return made

func _stack(box: BoxContainer, node: Dictionary) -> BoxContainer:
	box.add_theme_constant_override(&"separation", _gap(node))
	for child: String in node.children:
		var control := _build(child)
		_give_size(control, window.nodes[child], "width" if node.type == "row" else "height")
		box.add_child(control)
	return box

static func _gap(node: Dictionary) -> int:
	return UiTheme.space(node.gap) if node.gap is String else node.gap

func _button(node: Dictionary) -> Button:
	if node.icon == "close":
		return CloseButton.new()
	if not node.icon.is_empty():
		return IconButton.new(node.icon)
	var button := Button.new()
	button.text = node.text
	button.focus_mode = Control.FOCUS_NONE
	if node.do in WITH_A_HAND:
		button.mouse_default_cursor_shape = Control.CURSOR_POINTING_HAND
	return button

func _slots(name_of: String, node: Dictionary) -> Control:
	var grid: Control
	if node.places.is_empty():
		var bag := InventoryPanel.new(node.count, node.cell)
		bag.flush = node.flush
		bag.across = node.across
		bag.fixed = node.drag.is_empty()
		bag.counts_all = node.bind == "shop.slots"  # there "none left" is news
		var fit := Vector2(maxi(node.across, 1), maxi(node.rows, 1))
		var bar := 0.0 if node.across > 0 and node.count <= node.across * node.rows else InventoryPanel.BAR
		bag.custom_minimum_size = fit * node.cell + Vector2(bar, 0.0)
		bag.moved.connect(func(from: int, to: int) -> void: _moved(name_of, from, to))
		grid = bag
	else:
		grid = WornGrid.new(node.cell, node.places)
		if node.bind == "implants.slots":
			grid.names_of = "implant_slots"
			grid.one_line = true
	grid.style = node.style
	grid.library = _library
	grid.clicked.connect(func(slot: int) -> void:
		if first_say.is_valid() and first_say.call(name_of, slot):
			return
		var offered := entries(name_of, slot) if grid.items.has(slot) else []
		if not offered.is_empty():
			chosen.emit(offered[0]))
	grid.menu_requested.connect(func(slot: int, at: Vector2) -> void: menu_requested.emit(entries(name_of, slot), at))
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
