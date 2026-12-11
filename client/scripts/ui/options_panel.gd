extends "res://scripts/ui/board.gd"
## The Settings window: a list of pages on the left, the chosen one on the right. A new kind of setting is a new page
## or a new row on one. It only shows what it is told and says what was picked.

## `0` off, `1` short, `2` full.
signal dev_view_picked(mode: int)
signal overlay_toggled(name: String, on: bool)
## A developer command to send, such as `::tick pause`.
signal command_pressed(text: String)

const SIZE := Vector2(620, 400)
const PAGES_WIDTH := 150.0
const DEV_VIEW := ["Off", "Short", "Full"]
const TICKS := [
	["Pause", "::tick pause"], ["Step 1 tick", "::tick step"], ["Step 1 beat", "::tick step 6"],
	["Resume", "::tick resume"],
]

var _pages := {}  # name -> Control
var _tabs := {}  # name -> Button
var _list := VBoxContainer.new()
var _holder := MarginContainer.new()
var _dev_view := {}  # mode -> Button
var _boxes := {}  # overlay name -> CheckBox
var _commands := {}  # command -> Button

## `overlays` is `name -> title`; `developer` adds the Developer page.
func _init(overlays: Dictionary = {}, developer := false) -> void:
	super("Settings", SIZE)
	var columns := HBoxContainer.new()
	columns.add_theme_constant_override(&"separation", UiTheme.PAD)
	columns.size_flags_vertical = Control.SIZE_EXPAND_FILL
	body.add_child(columns)
	_list.custom_minimum_size.x = PAGES_WIDTH
	_list.add_theme_constant_override(&"separation", UiTheme.TIGHT)
	columns.add_child(_list)
	_holder.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	columns.add_child(_holder)

	var display := _page("Display")
	display.add_child(_heading("Developer figures (F1)"))
	var modes := HBoxContainer.new()
	var group := ButtonGroup.new()
	for mode in DEV_VIEW.size():
		var button := _button(DEV_VIEW[mode], func() -> void: dev_view_picked.emit(mode))
		button.toggle_mode = true
		button.button_group = group
		modes.add_child(button)
		_dev_view[mode] = button
	display.add_child(modes)

	if developer:
		var dev := _page("Developer")
		dev.add_child(_heading("Overlays"))
		var grid := GridContainer.new()
		grid.columns = 2
		grid.add_theme_constant_override(&"h_separation", UiTheme.PAD)
		for name: String in overlays:
			var box := CheckBox.new()
			box.text = overlays[name]
			box.focus_mode = Control.FOCUS_NONE
			box.toggled.connect(func(on: bool) -> void: overlay_toggled.emit(name, on))
			grid.add_child(box)
			_boxes[name] = box
		dev.add_child(grid)
		dev.add_child(_heading("Server ticks"))
		var ticks := HBoxContainer.new()
		for entry: Array in TICKS:
			ticks.add_child(_command(entry[0], entry[1]))
		dev.add_child(ticks)
		dev.add_child(_heading("Creatures"))
		var creatures := HBoxContainer.new()
		creatures.add_child(_command("Remove spawned", "::spawn clear"))
		dev.add_child(creatures)
	show_page("Display")

## Show what is set now, without saying that anything was picked.
func refresh(dev_view_mode: int, overlays_on: Array) -> void:
	_dev_view[dev_view_mode].set_pressed_no_signal(true)
	for name: String in _boxes:
		_boxes[name].set_pressed_no_signal(overlays_on.has(name))

func show_page(name: String) -> void:
	for page: String in _pages:
		_pages[page].visible = page == name
		_tabs[page].set_pressed_no_signal(page == name)

func pages() -> Array:
	return _pages.keys()

func dev_view_button(mode: int) -> Button:
	return _dev_view[mode]

func overlay_box(name: String) -> CheckBox:
	return _boxes.get(name)

func command_button(command: String) -> Button:
	return _commands.get(command)

func _page(name: String) -> VBoxContainer:
	var tab := _button(name, show_page.bind(name))
	tab.toggle_mode = true
	tab.alignment = HORIZONTAL_ALIGNMENT_LEFT
	_list.add_child(tab)
	_tabs[name] = tab
	var page := VBoxContainer.new()
	page.add_theme_constant_override(&"separation", UiTheme.GAP)
	_holder.add_child(page)
	_pages[name] = page
	return page

func _heading(text: String) -> Label:
	var label := Label.new()
	label.text = text
	label.add_theme_color_override(&"font_color", UiTheme.AMBER)
	return label

func _button(text: String, pressed: Callable) -> Button:
	var button := Button.new()
	button.text = text
	button.focus_mode = Control.FOCUS_NONE
	button.mouse_default_cursor_shape = Control.CURSOR_POINTING_HAND
	button.pressed.connect(pressed)
	return button

func _command(text: String, command: String) -> Button:
	var button := _button(text, func() -> void: command_pressed.emit(command))
	_commands[command] = button
	return button
