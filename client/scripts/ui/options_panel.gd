extends "res://scripts/ui/board.gd"
## The Settings window: a list of pages on the left, the chosen one on the right. A new kind of setting is a new page
## or a new row on one. It only shows what it is told and says what was picked.

## `0` off, `1` short, `2` full.
signal dev_view_picked(mode: int)
## Window face opacity picked, from `UiTheme.MIN_OPACITY` to 1.
signal opacity_changed(value: float)
signal click_through_toggled(on: bool)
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
var _opacity := HSlider.new()
var _opacity_label := Label.new()
var _through := CheckBox.new()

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
	display.add_child(_heading("Interface scale"))
	var scale_row := HBoxContainer.new()
	scale_row.add_theme_constant_override(&"separation", UiTheme.GAP)
	var scale := HSlider.new()
	scale.min_value = 75.0
	scale.max_value = 200.0
	scale.step = 5.0
	scale.value = 100.0
	scale.editable = false  # a place held for it: nothing scales yet
	scale.custom_minimum_size.x = 200.0
	scale.focus_mode = Control.FOCUS_NONE
	scale.tooltip_text = "Not available yet: the size of the whole interface, 75% to 200%."
	var scale_label := Label.new()
	scale_label.text = "100%  (not in use yet)"
	scale_label.add_theme_color_override(&"font_color", UiTheme.DIM)
	scale_row.add_child(scale)
	scale_row.add_child(scale_label)
	display.add_child(scale_row)
	display.add_child(_heading("Window opacity"))
	var fade := HBoxContainer.new()
	fade.add_theme_constant_override(&"separation", UiTheme.GAP)
	_opacity.min_value = UiTheme.MIN_OPACITY * 100.0
	_opacity.max_value = 100.0
	_opacity.step = 5.0
	_opacity.value = 100.0
	_opacity.custom_minimum_size.x = 200.0
	_opacity.focus_mode = Control.FOCUS_NONE
	_opacity.tooltip_text = "How solid the window backgrounds are. Text and frames stay as they are."
	_opacity.value_changed.connect(func(percent: float) -> void:
		_opacity_label.text = "%d%%" % percent
		opacity_changed.emit(percent / 100.0))
	_opacity_label.text = "100%"
	fade.add_child(_opacity)
	fade.add_child(_opacity_label)
	display.add_child(fade)
	_through.text = "Click through the message lines"
	_through.tooltip_text = "Clicks on the lines in the Messages window pass to the world until you start to chat (Enter). The title bar, the box to type in and Send stay solid."
	_through.focus_mode = Control.FOCUS_NONE
	_through.toggled.connect(func(on: bool) -> void: click_through_toggled.emit(on))
	display.add_child(_through)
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

## Show the window settings as they are now, without saying that anything was picked.
func show_window_settings(opacity: float, click_through: bool) -> void:
	_opacity.set_value_no_signal(opacity * 100.0)
	_opacity_label.text = "%d%%" % roundi(opacity * 100.0)
	_through.set_pressed_no_signal(click_through)

func opacity_slider() -> HSlider:
	return _opacity

func click_through_box() -> CheckBox:
	return _through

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
