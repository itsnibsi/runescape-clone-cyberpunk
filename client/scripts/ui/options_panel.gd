extends "res://scripts/ui/board.gd"
## The Settings window: a list of pages on the left, the chosen one on the right. A new kind of setting is a new page
## or a new row on one. It only shows what it is told and says what was picked.

const Text := preload("res://scripts/ui/widgets/text.gd")
const ActionButton := preload("res://scripts/ui/widgets/action_button.gd")
const DisplayPrefs := preload("res://scripts/ui/display_prefs.gd")
const FRAME_CAPS := [0, 30, 60, 120, 144, 240]

## Something on the Graphics page was set; `name` is a key of `display_prefs.gd`'s defaults.
signal graphics_changed(name: String, value: Variant)
## `0` off, `1` short, `2` full.
signal dev_view_picked(mode: int)
## Window face opacity picked, from `UiTheme.MIN_OPACITY` to 1.
signal opacity_changed(value: float)
## The interface scale in percent, once the slider is let go (the layout changes size under the pointer while dragging).
signal scale_changed(percent: int)
signal click_through_toggled(on: bool)
## `name` is `reduced_motion` or `reduced_flicker`.
signal accessibility_toggled(name: String, on: bool)
signal overlay_toggled(name: String, on: bool)
## A developer command to send, such as `::tick pause`.
signal command_pressed(text: String)

## Fixed whatever the page: sized for a 1080p screen, and still inside 1024 x 640.
const SIZE := Vector2(900, 600)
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
var _scale := HSlider.new()
var _scale_label := Label.new()
var _opacity := HSlider.new()
var _opacity_label := Label.new()
var _through := CheckBox.new()
var _access := {}  # setting name -> CheckBox
var _graphics := {}  # setting name -> the control that shows it
var _speed_label := Label.new()
var _binds: Variant  # the `Keybinds` being changed, once the Controls page is built
var _key_buttons := {}  # "action:index" -> Button
var _waiting := ""  # the key button waiting for a press, as "action:index"
var _notice := Label.new()

## `overlays` is `name -> title`; `developer` adds the Developer page; `binds` (a `keybinds.gd`) adds Controls.
func _init(overlays: Dictionary = {}, developer := false, binds: Variant = null) -> void:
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
	_scale.min_value = 75.0
	_scale.max_value = 200.0
	_scale.step = 5.0
	_scale.value = 100.0
	_scale.custom_minimum_size.x = 200.0
	_scale.focus_mode = Control.FOCUS_NONE
	_scale.tooltip_text = "The size of the whole interface, 75% to 200%. It changes when you let go."
	_scale.value_changed.connect(func(percent: float) -> void: _scale_label.text = "%d%%" % percent)
	_scale.drag_ended.connect(func(_moved: bool) -> void: scale_changed.emit(roundi(_scale.value)))
	_scale_label.text = "100%"
	scale_row.add_child(_scale)
	scale_row.add_child(_scale_label)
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

	_build_graphics()
	var access := _page("Accessibility")
	access.add_child(_heading("Motion and light"))
	for entry: Array in [
		["reduced_motion", "Reduce motion", "Click marks, experience gains and the like appear where they end up instead of sliding there."],
		["reduced_flicker", "Reduce flicker", "Lamps and fires burn steadily instead of wavering."],
	]:
		var box := CheckBox.new()
		box.text = entry[1]
		box.tooltip_text = entry[2]
		box.focus_mode = Control.FOCUS_NONE
		box.toggled.connect(func(on: bool) -> void: accessibility_toggled.emit(entry[0], on))
		access.add_child(box)
		_access[entry[0]] = box
	var later := Label.new()
	later.text = "Colour-blind palettes: not yet."
	later.add_theme_color_override(&"font_color", UiTheme.DIM)
	access.add_child(later)
	if binds != null:
		show_controls(binds)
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

func _build_graphics() -> void:
	var page := _page("Graphics")
	page.add_child(_heading("Screen"))
	for entry: Array in [
		["fullscreen", "Full screen", "The game takes the whole screen."],
		["vsync", "Wait for the screen (VSync)", "No tearing. Turning it off can make the pointer feel a little quicker."],
		["shadows", "Shadows from the sun", "Turn off if the game runs badly. Lamps still light the ground."],
	]:
		var box := CheckBox.new()
		box.text = entry[1]
		box.tooltip_text = entry[2]
		box.focus_mode = Control.FOCUS_NONE
		box.set_pressed_no_signal(DisplayPrefs.DEFAULTS[entry[0]])
		box.toggled.connect(func(on: bool) -> void: graphics_changed.emit(entry[0], on))
		page.add_child(box)
		_graphics[entry[0]] = box
	page.add_child(_heading("Frames a second, at most"))
	var caps := OptionButton.new()
	for cap: int in FRAME_CAPS:
		caps.add_item("No limit" if cap == 0 else str(cap))
	caps.focus_mode = Control.FOCUS_NONE
	caps.size_flags_horizontal = Control.SIZE_SHRINK_BEGIN
	caps.custom_minimum_size.x = 200.0
	caps.item_selected.connect(func(index: int) -> void: graphics_changed.emit("frame_cap", FRAME_CAPS[index]))
	page.add_child(caps)
	_graphics.frame_cap = caps
	page.add_child(_heading("Camera turning speed"))
	var row := HBoxContainer.new()
	row.add_theme_constant_override(&"separation", UiTheme.GAP)
	var speed := HSlider.new()
	speed.min_value = 25.0
	speed.max_value = 300.0
	speed.step = 25.0
	speed.value = 100.0
	speed.custom_minimum_size.x = 200.0
	speed.focus_mode = Control.FOCUS_NONE
	speed.tooltip_text = "For the arrow keys, WASD and dragging with the middle button."
	speed.value_changed.connect(func(percent: float) -> void:
		_speed_label.text = "%d%%" % percent
		graphics_changed.emit("camera_speed", int(percent)))
	_speed_label.text = "100%"
	row.add_child(speed)
	row.add_child(_speed_label)
	page.add_child(row)
	_graphics.camera_speed = speed

## Show the Graphics page as `values` has it, without saying that anything was picked.
func show_graphics(values: Dictionary) -> void:
	for name: String in ["fullscreen", "vsync", "shadows"]:
		(_graphics[name] as CheckBox).set_pressed_no_signal(values[name])
	(_graphics.frame_cap as OptionButton).select(maxi(FRAME_CAPS.find(values.frame_cap), 0))
	(_graphics.camera_speed as HSlider).set_value_no_signal(values.camera_speed)
	_speed_label.text = "%d%%" % values.camera_speed

func graphics_control(name: String) -> Control:
	return _graphics.get(name)

## Show what is set now, without saying that anything was picked.
func refresh(dev_view_mode: int, overlays_on: Array) -> void:
	_dev_view[dev_view_mode].set_pressed_no_signal(true)
	for name: String in _boxes:
		_boxes[name].set_pressed_no_signal(overlays_on.has(name))

func scale_slider() -> HSlider:
	return _scale

## Show the window settings as they are now, without saying that anything was picked.
func show_window_settings(opacity: float, click_through: bool, scale_percent := 100) -> void:
	_scale.set_value_no_signal(scale_percent)
	_scale_label.text = "%d%%" % scale_percent
	_opacity.set_value_no_signal(opacity * 100.0)
	_opacity_label.text = "%d%%" % roundi(opacity * 100.0)
	_through.set_pressed_no_signal(click_through)

## Build the Controls page for `binds` (a `keybinds.gd`): one row per action, two keys each. A click on a key waits for
## the next press; `Esc` leaves it, `Backspace` or `Delete` clears it.
func show_controls(binds: Variant) -> void:
	_binds = binds
	var page := _page("Controls")
	page.add_child(_heading("Keys"))
	_notice.add_theme_color_override(&"font_color", UiTheme.DIM)
	var row := HBoxContainer.new()
	row.add_theme_constant_override(&"separation", UiTheme.GAP)
	var reset := _button("Reset keys", func() -> void:
		_waiting = ""
		_binds.reset()
		_notice.text = "Keys are back to their defaults.")
	reset.tooltip_text = "Every key on this page back to how it started."
	row.add_child(reset)
	row.add_child(_notice)
	page.add_child(row)
	var grid := GridContainer.new()
	grid.columns = 3
	grid.add_theme_constant_override(&"h_separation", UiTheme.GAP)
	grid.add_theme_constant_override(&"v_separation", UiTheme.TIGHT)
	for action: Dictionary in _binds.ACTIONS:
		var title := Label.new()
		title.text = action.title
		title.custom_minimum_size.x = 320.0
		grid.add_child(title)
		for index in _binds.PER_ACTION:
			var tag := "%s:%d" % [action.id, index]
			var button := _button("", func() -> void: _wait_for_key(tag))
			button.custom_minimum_size.x = 96.0
			grid.add_child(button)
			_key_buttons[tag] = button
	page.add_child(grid)
	_binds.changed.connect(_show_keys)
	_show_keys()

## The key button for `action`'s `index`th key, for tests.
func key_button(action: String, index: int) -> Button:
	return _key_buttons.get("%s:%d" % [action, index])

func notice_text() -> String:
	return _notice.text

func _wait_for_key(tag: String) -> void:
	_waiting = tag
	_notice.text = "Press the new key. Esc keeps the old one, Backspace clears it."
	_show_keys()

func _show_keys() -> void:
	for tag: String in _key_buttons:
		var parts := tag.split(":")
		var key: int = _binds.keys(parts[0])[int(parts[1])]
		_key_buttons[tag].text = "Press a key…" if tag == _waiting else ("—" if key == 0 else _binds.key_name(key))

## While a key button waits, the next key press is its answer and goes no further.
func _input(event: InputEvent) -> void:
	if _waiting.is_empty() or not event is InputEventKey or not event.pressed or event.echo:
		return
	if event.keycode in [KEY_CTRL, KEY_SHIFT, KEY_ALT, KEY_META]:
		return
	get_viewport().set_input_as_handled()
	var tag := _waiting
	_waiting = ""
	var parts := tag.split(":")
	if event.keycode == KEY_ESCAPE:
		_notice.text = ""
	else:
		var key: int = 0 if event.keycode in [KEY_BACKSPACE, KEY_DELETE] else (event.keycode if event.keycode != KEY_NONE else event.physical_keycode)
		var lost: String = _binds.set_key(parts[0], int(parts[1]), key)
		if lost == "fixed":
			_notice.text = "%s has a fixed job and cannot be used." % _binds.key_name(key)
		elif lost.is_empty():
			_notice.text = ""
		else:
			_notice.text = "%s was taken from: %s." % [_binds.key_name(key), lost]
	_show_keys()

## Show the accessibility settings as they are now, without saying that anything was picked.
func show_accessibility(reduced_motion: bool, reduced_flicker: bool) -> void:
	_access.reduced_motion.set_pressed_no_signal(reduced_motion)
	_access.reduced_flicker.set_pressed_no_signal(reduced_flicker)

func access_box(name: String) -> CheckBox:
	return _access.get(name)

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
	page.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	# A page that is longer than the window scrolls; it never makes the window grow.
	var scroll := ScrollContainer.new()
	scroll.horizontal_scroll_mode = ScrollContainer.SCROLL_MODE_DISABLED
	scroll.add_child(page)
	_holder.add_child(scroll)
	_pages[name] = scroll
	return page

func _heading(text: String) -> Label:
	return Text.heading(text)

func _button(text: String, pressed: Callable) -> Button:
	return ActionButton.make(text, pressed)

func _command(text: String, command: String) -> Button:
	var button := _button(text, func() -> void: command_pressed.emit(command))
	_commands[command] = button
	return button
