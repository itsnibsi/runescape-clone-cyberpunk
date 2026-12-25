extends "res://scripts/ui/board.gd"
## The Settings panel: docked to the left so the game stays in view beside it, pages along the top. A new kind of setting
## is a new page or a new row on one. It only shows what it is told and says what was picked.

const Text := preload("res://scripts/ui/widgets/text.gd")
const ActionButton := preload("res://scripts/ui/widgets/action_button.gd")
const DisplayPrefs := preload("res://scripts/ui/display_prefs.gd")
const Quality := preload("res://scripts/quality.gd")
const COST_WORDS := {"light": "Light on the frame rate.", "medium": "Some cost.", "heavy": "Heavy."}
## Which keys go under which heading on the Controls page, by the start of the action's id.
const KEY_GROUPS := [["Moving", ["forward", "back", "turn_", "strafe_", "jump", "dodge", "parry", "autorun", "run"]],
	["General", ["interact", "target", "map", "lock"]], ["Camera", ["tilt_"]], ["Abilities", ["slot_"]]]
const FRAME_CAPS := [0, 30, 60, 120, 144, 240]

## A quality level or preset was picked; `levels` is the whole set, effect id -> level.
signal quality_picked(levels: Dictionary)
## A display, camera or sound setting was set; `name` is a key of `display_prefs.gd`'s defaults.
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
signal render_mode_picked(name: String)
signal render_kind_toggled(kind: String, shown: bool)
signal render_reset
## A developer command to send, such as `::tick pause`.
signal command_pressed(text: String)

## Wide enough for a label and two key buttons, narrow enough to leave the game most of a 1024 px screen.
const WIDTH := 380.0
const DEV_VIEW := ["Off", "Short", "Full"]
const TICKS := [
	["Pause", "::tick pause"], ["Step 1 tick", "::tick step"], ["Step 1 beat", "::tick step 6"],
	["Resume", "::tick resume"],
]

var _pages := {}  # name -> Control
var _tabs := {}  # name -> Button
var _list := HFlowContainer.new()
var _levels: Dictionary = Quality.PRESETS[Quality.DEFAULT_PRESET].duplicate()
var _effects := {}  # effect id -> OptionButton
var _presets := {}  # preset name -> Button
var _custom: Label
var _fps := Label.new()
var _holder := MarginContainer.new()
var _dev_view := {}  # mode -> Button
var _boxes := {}  # overlay name -> CheckBox
var _commands := {}  # command -> Button
var _render_modes := {}  # mode name -> Button
var _render_kinds := {}  # kind -> CheckBox
var _scale := HSlider.new()
var _scale_label := Label.new()
var _opacity := HSlider.new()
var _opacity_label := Label.new()
var _through := CheckBox.new()
var _access := {}  # setting name -> CheckBox
var _graphics := {}  # setting name -> the control that shows it
var _speed_label := Label.new()
var _readouts := {}  # sound setting name -> the label beside its slider
var _binds: Variant  # the `Keybinds` being changed, once the Controls page is built
var _key_buttons := {}  # "action:index" -> Button
var _waiting := ""  # the key button waiting for a press, as "action:index"
var _notice := Label.new()

## `overlays`, `render_modes` and `render_kinds` are `name -> title`; `developer` adds the Developer page; `binds` (a `keybinds.gd`) adds
## Controls.
func _init(overlays: Dictionary = {}, developer := false, binds: Variant = null, render_modes: Dictionary = {},
		render_kinds: Dictionary = {}) -> void:
	super("Settings", Vector2(WIDTH, 0.0))
	dock_left(WIDTH)
	body.add_theme_constant_override(&"separation", UiTheme.GAP)
	_list.add_theme_constant_override(&"h_separation", UiTheme.TIGHT)
	_list.add_theme_constant_override(&"v_separation", UiTheme.TIGHT)
	body.add_child(_list)
	_holder.size_flags_vertical = Control.SIZE_EXPAND_FILL
	body.add_child(_holder)

	_build_graphics()
	var interface := _page("Interface")
	interface.add_child(_heading("Interface scale"))
	interface.add_child(_slider_row(_scale, _scale_label, 75.0, 200.0, 5.0,
		"The size of the whole interface, 75% to 200%. It changes when you let go."))
	_scale.value_changed.connect(func(percent: float) -> void: _scale_label.text = "%d%%" % percent)
	_scale.drag_ended.connect(func(_moved: bool) -> void: scale_changed.emit(roundi(_scale.value)))
	interface.add_child(_heading("Window opacity"))
	interface.add_child(_slider_row(_opacity, _opacity_label, UiTheme.MIN_OPACITY * 100.0, 100.0, 5.0,
		"How solid the window backgrounds are. Text and frames stay as they are."))
	_opacity.value_changed.connect(func(percent: float) -> void:
		_opacity_label.text = "%d%%" % percent
		opacity_changed.emit(percent / 100.0))
	interface.add_child(_heading("Messages"))
	_through.text = "Click through the message lines"
	_through.focus_mode = Control.FOCUS_NONE
	_through.toggled.connect(func(on: bool) -> void: click_through_toggled.emit(on))
	interface.add_child(_through)
	interface.add_child(_note("Clicks on the lines pass to the world until you start to chat."))

	var sound := _page("Sound")
	for entry: Array in [["volume", "Everything", "The whole game."],
			["air_volume", "Weather and places", "Rain, wind, crickets and the hum of a town."],
			["fight_volume", "Fighting", "Blows, parries and the warning before a heavy one."]]:
		var loud := HSlider.new()
		var readout := Label.new()
		sound.add_child(_heading(entry[1]))
		sound.add_child(_slider_row(loud, readout, 0.0, 100.0, 5.0, entry[2]))
		loud.value_changed.connect(func(percent: float) -> void:
			readout.text = "%d%%" % percent
			graphics_changed.emit(entry[0], int(percent)))
		_graphics[entry[0]] = loud
		_readouts[entry[0]] = readout

	var controls := _page("Controls")
	controls.add_child(_heading("Camera turning speed"))
	var speed := HSlider.new()
	controls.add_child(_slider_row(speed, _speed_label, 25.0, 300.0, 25.0,
		"For the arrow keys, WASD and dragging with the middle button."))
	speed.value_changed.connect(func(percent: float) -> void:
		_speed_label.text = "%d%%" % percent
		graphics_changed.emit("camera_speed", int(percent)))
	_graphics.camera_speed = speed
	if binds != null:
		_build_keys(controls, binds)

	var access := _page("Accessibility")
	access.add_child(_heading("Motion and light"))
	for entry: Array in [
		["reduced_motion", "Reduce motion", "Click marks, experience gains and the like appear where they end up instead of sliding there."],
		["reduced_flicker", "Reduce flicker", "Lamps and fires burn steadily instead of wavering."],
	]:
		var box := CheckBox.new()
		box.text = entry[1]
		box.focus_mode = Control.FOCUS_NONE
		box.toggled.connect(func(on: bool) -> void: accessibility_toggled.emit(entry[0], on))
		access.add_child(box)
		access.add_child(_note(entry[2]))
		_access[entry[0]] = box
	access.add_child(_note("Colour-blind palettes: not yet."))

	var figures := interface
	if developer:
		figures = _page("Developer")
	figures.add_child(_heading("Performance figures (F1)"))
	var modes := HBoxContainer.new()
	var group := ButtonGroup.new()
	for mode in DEV_VIEW.size():
		var button := _button(DEV_VIEW[mode], func() -> void: dev_view_picked.emit(mode))
		button.toggle_mode = true
		button.button_group = group
		modes.add_child(button)
		_dev_view[mode] = button
	figures.add_child(modes)
	if developer:
		var dev := figures
		if not render_modes.is_empty():
			_build_render(dev, render_modes, render_kinds)
		dev.add_child(_heading("Overlays"))
		for name: String in overlays:
			var box := CheckBox.new()
			box.text = overlays[name]
			box.focus_mode = Control.FOCUS_NONE
			box.toggled.connect(func(on: bool) -> void: overlay_toggled.emit(name, on))
			dev.add_child(box)
			_boxes[name] = box
		dev.add_child(_heading("Server ticks"))
		var ticks := HFlowContainer.new()
		for entry: Array in TICKS:
			ticks.add_child(_command(entry[0], entry[1]))
		dev.add_child(ticks)
		dev.add_child(_heading("Creatures"))
		var creatures := HBoxContainer.new()
		creatures.add_child(_command("Remove spawned", "::spawn clear"))
		dev.add_child(creatures)
	show_page("Graphics")

func _build_render(page: Control, modes: Dictionary, kinds: Dictionary) -> void:
	page.add_child(_heading("View as"))
	var row := HFlowContainer.new()
	var group := ButtonGroup.new()
	for name: String in modes:
		var button := _button(modes[name], func() -> void: render_mode_picked.emit(name))
		button.toggle_mode = true
		button.button_group = group
		row.add_child(button)
		_render_modes[name] = button
	page.add_child(row)
	if not kinds.is_empty():
		page.add_child(_heading("Show"))
	for kind: String in kinds:
		var box := CheckBox.new()
		box.text = kinds[kind]
		box.focus_mode = Control.FOCUS_NONE
		box.set_pressed_no_signal(true)
		box.toggled.connect(func(on: bool) -> void: render_kind_toggled.emit(kind, on))
		page.add_child(box)
		_render_kinds[kind] = box
	var reset := _button("Reset", func() -> void: render_reset.emit())
	reset.size_flags_horizontal = Control.SIZE_SHRINK_BEGIN
	page.add_child(reset)

## Show the rendering mode and kinds that are on, without saying that anything was picked.
func show_render(mode: String, hidden: Array = []) -> void:
	for kind: String in _render_kinds:
		_render_kinds[kind].set_pressed_no_signal(not hidden.has(kind))
	for name: String in _render_modes:
		_render_modes[name].set_pressed_no_signal(name == mode)

func render_mode_button(name: String) -> Button:
	return _render_modes.get(name)

func render_kind_box(kind: String) -> CheckBox:
	return _render_kinds.get(kind)

func _note(text: String) -> Label:
	var note := Label.new()
	note.text = text
	note.theme_type_variation = &"Note"
	note.add_theme_color_override(&"font_color", UiTheme.DIM)
	note.autowrap_mode = TextServer.AUTOWRAP_WORD_SMART
	note.custom_minimum_size.x = 100.0
	return note

func _slider_row(slider: HSlider, readout: Label, least: float, most: float, step: float, about: String) -> VBoxContainer:
	var rows := VBoxContainer.new()
	var row := HBoxContainer.new()
	row.add_theme_constant_override(&"separation", UiTheme.GAP)
	slider.min_value = least
	slider.max_value = most
	slider.step = step
	slider.set_value_no_signal(100.0)
	slider.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	slider.size_flags_vertical = Control.SIZE_SHRINK_CENTER
	slider.focus_mode = Control.FOCUS_NONE
	readout.text = "100%"
	readout.custom_minimum_size.x = 44.0
	row.add_child(slider)
	row.add_child(readout)
	rows.add_child(row)
	rows.add_child(_note(about))
	return rows

func _build_graphics() -> void:
	var page := _page("Graphics")
	var top := HBoxContainer.new()
	var heading := _heading("Quality")
	heading.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	top.add_child(heading)
	_fps.theme_type_variation = &"Note"
	top.add_child(_fps)
	page.add_child(top)
	var presets := HBoxContainer.new()
	presets.add_theme_constant_override(&"separation", UiTheme.TIGHT)
	for name: String in Quality.PRESETS:
		var button := _button(name, func() -> void:
			show_quality(Quality.PRESETS[name])
			quality_picked.emit(_levels.duplicate()))
		button.toggle_mode = true
		button.size_flags_horizontal = Control.SIZE_EXPAND_FILL
		presets.add_child(button)
		_presets[name] = button
	page.add_child(presets)
	_custom = _note("Custom: your own mix. Pick a preset to start over.")
	page.add_child(_custom)
	var group := ""
	for effect: Dictionary in Quality.EFFECTS:
		if effect.group != group:
			group = effect.group
			page.add_child(_heading(group))
		var row := HBoxContainer.new()
		var title := Label.new()
		title.text = effect.title
		title.size_flags_horizontal = Control.SIZE_EXPAND_FILL
		row.add_child(title)
		var pick := OptionButton.new()
		for level: String in effect.levels:
			pick.add_item(level)
		pick.focus_mode = Control.FOCUS_NONE
		pick.custom_minimum_size.x = 108.0
		pick.item_selected.connect(func(index: int) -> void:
			var levels := _levels.duplicate()
			levels[effect.id] = index
			show_quality(levels)
			quality_picked.emit(levels))
		row.add_child(pick)
		page.add_child(row)
		var about: String = effect.about
		if COST_WORDS.has(effect.cost):
			about += " " + COST_WORDS[effect.cost]
		page.add_child(_note(about))
		_effects[effect.id] = pick
	page.add_child(_heading("Screen"))
	for entry: Array in [["fullscreen", "Full screen"], ["vsync", "Wait for the screen (VSync)"],
			["see_through", "Fade trees and buildings that hide you"],
			["camera_kick", "Shake the camera a little on heavy blows"]]:
		var box := CheckBox.new()
		box.text = entry[1]
		box.focus_mode = Control.FOCUS_NONE
		box.set_pressed_no_signal(DisplayPrefs.DEFAULTS[entry[0]])
		box.toggled.connect(func(on: bool) -> void: graphics_changed.emit(entry[0], on))
		page.add_child(box)
		_graphics[entry[0]] = box
	var ways_row := HBoxContainer.new()
	var ways_title := Label.new()
	ways_title.text = "Controls"
	ways_title.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	ways_row.add_child(ways_title)
	var ways := OptionButton.new()
	for way: String in ["Click to walk", "Behind you", "Overhead"]:
		ways.add_item(way)
	ways.focus_mode = Control.FOCUS_NONE
	ways.custom_minimum_size.x = 108.0
	ways.item_selected.connect(func(index: int) -> void: graphics_changed.emit("controls", index))
	ways_row.add_child(ways)
	page.add_child(ways_row)
	_graphics.controls = ways
	var cap_row := HBoxContainer.new()
	var cap_title := Label.new()
	cap_title.text = "Frame limit"
	cap_title.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	cap_row.add_child(cap_title)
	var caps := OptionButton.new()
	for cap: int in FRAME_CAPS:
		caps.add_item("None" if cap == 0 else str(cap))
	caps.focus_mode = Control.FOCUS_NONE
	caps.custom_minimum_size.x = 108.0
	caps.item_selected.connect(func(index: int) -> void: graphics_changed.emit("frame_cap", FRAME_CAPS[index]))
	cap_row.add_child(caps)
	page.add_child(cap_row)
	_graphics.frame_cap = caps
	show_quality(_levels)

## Show these quality levels, without saying that anything was picked.
func show_quality(levels: Dictionary) -> void:
	_levels = levels.duplicate()
	for id: String in _effects:
		(_effects[id] as OptionButton).select(_levels[id])
	var name: String = Quality.preset_of(_levels)
	for preset: String in _presets:
		(_presets[preset] as Button).set_pressed_no_signal(preset == name)
	_custom.visible = name == "Custom"

func effect_control(id: String) -> OptionButton:
	return _effects.get(id)

func preset_button(name: String) -> Button:
	return _presets.get(name)

func _process(_delta: float) -> void:
	if visible:
		_fps.text = "%d fps" % Engine.get_frames_per_second()

## Show the Graphics page as `values` has it, without saying that anything was picked.
func show_graphics(values: Dictionary) -> void:
	for name: String in ["fullscreen", "vsync", "see_through", "camera_kick"]:
		(_graphics[name] as CheckBox).set_pressed_no_signal(values.get(name, false))
	(_graphics.frame_cap as OptionButton).select(maxi(FRAME_CAPS.find(values.frame_cap), 0))
	(_graphics.controls as OptionButton).select(values.get("controls", 0))
	(_graphics.camera_speed as HSlider).set_value_no_signal(values.camera_speed)
	_speed_label.text = "%d%%" % values.camera_speed
	for name: String in _readouts:
		(_graphics[name] as HSlider).set_value_no_signal(values[name])
		_readouts[name].text = "%d%%" % values[name]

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

## The keys of `binds` (a `keybinds.gd`), grouped, two buttons to an action. A click on a key waits for the next press;
## `Esc` leaves it, `Backspace` or `Delete` clears it.
func _build_keys(page: VBoxContainer, binds: Variant) -> void:
	_binds = binds
	for group: Array in KEY_GROUPS:
		page.add_child(_heading(group[0]))
		var grid := GridContainer.new()
		grid.columns = 3
		grid.add_theme_constant_override(&"h_separation", UiTheme.TIGHT)
		grid.add_theme_constant_override(&"v_separation", UiTheme.TIGHT)
		for action: Dictionary in _binds.ACTIONS:
			if not (group[1] as Array).any(func(start: String) -> bool: return String(action.id).begins_with(start)):
				continue
			var title := Label.new()
			title.text = action.title
			title.autowrap_mode = TextServer.AUTOWRAP_WORD_SMART
			title.size_flags_horizontal = Control.SIZE_EXPAND_FILL
			title.custom_minimum_size.x = 130.0
			grid.add_child(title)
			for index in _binds.PER_ACTION:
				var tag := "%s:%d" % [action.id, index]
				var button := _button("", func() -> void: _wait_for_key(tag))
				button.custom_minimum_size.x = 80.0
				grid.add_child(button)
				_key_buttons[tag] = button
		page.add_child(grid)
	_notice.add_theme_color_override(&"font_color", UiTheme.DIM)
	_notice.autowrap_mode = TextServer.AUTOWRAP_WORD_SMART
	_notice.custom_minimum_size.x = 100.0
	_notice.visible = false
	var reset := _button("Reset keys", func() -> void:
		_waiting = ""
		_binds.reset()
		_tell("Keys are back to their defaults."))
	reset.size_flags_horizontal = Control.SIZE_SHRINK_BEGIN
	page.add_child(reset)
	page.add_child(_notice)
	page.move_child(_notice, 3)
	_binds.changed.connect(_show_keys)
	_show_keys()

## The key button for `action`'s `index`th key, for tests.
func key_button(action: String, index: int) -> Button:
	return _key_buttons.get("%s:%d" % [action, index])

func notice_text() -> String:
	return _notice.text

## Say something under the keys' heading, or with "" take the line away.
func _tell(text: String) -> void:
	_notice.text = text
	_notice.visible = not text.is_empty()

func _wait_for_key(tag: String) -> void:
	_waiting = tag
	_tell("Press the new key. Esc keeps the old one, Backspace clears it.")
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
		_tell("")
	else:
		var key: int = 0 if event.keycode in [KEY_BACKSPACE, KEY_DELETE] else (event.keycode if event.keycode != KEY_NONE else event.physical_keycode)
		var lost: String = _binds.set_key(parts[0], int(parts[1]), key)
		if lost == "fixed":
			_tell("%s has a fixed job and cannot be used." % _binds.key_name(key))
		elif lost.is_empty():
			_tell("")
		else:
			_tell("%s was taken from: %s." % [_binds.key_name(key), lost])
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
