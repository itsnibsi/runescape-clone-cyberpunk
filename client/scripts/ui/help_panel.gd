extends Control
## The help window: the developer chat commands on the left, the controls on the right. `F2`, `::help` or the `Esc`
## screen opens it. Pressing a command puts it in the chat line.

## A command was pressed; `text` is what to start the chat line with.
signal command_picked(text: String)
## A place to go to was pressed (developer builds).
signal place_picked(place: String)

const UiTheme := preload("res://scripts/ui/ui_theme.gd")
const CloseButton := preload("res://scripts/ui/close_button.gd")
const SIZE := Vector2(760, 568)
const KEYS := [
	["Left click", "Walk there, or do the first thing offered"],
	["Right click", "Everything you can do there"],
	["R", "Run or walk"],
	["W A S D, arrows", "Turn and tilt the camera (or drag with the middle button)"],
	["Scroll", "Zoom; on the minimap, zoom the map"],
	["Minimap", "Click to walk; the compass faces north"],
	["Enter", "Chat; Esc leaves it"],
	["Esc", "Close what is open, else the menu"],
	["F1", "Developer figures: short, full, off"],
	["F2", "This window"],
]

var _panel := PanelContainer.new()
var _commands := VBoxContainer.new()
var _buttons := {}  # command name -> Button

func _init() -> void:
	theme = UiTheme.theme()
	visible = false
	mouse_filter = Control.MOUSE_FILTER_IGNORE
	set_anchors_preset(Control.PRESET_FULL_RECT)
	var middle := CenterContainer.new()
	middle.mouse_filter = Control.MOUSE_FILTER_IGNORE
	middle.set_anchors_preset(Control.PRESET_FULL_RECT)
	add_child(middle)
	_panel.theme_type_variation = &"BoardPanel"
	_panel.custom_minimum_size = SIZE
	_panel.gui_input.connect(_on_panel_input)
	middle.add_child(_panel)
	var rows := VBoxContainer.new()
	rows.add_theme_constant_override(&"separation", UiTheme.GAP)
	_panel.add_child(rows)

	var top := HBoxContainer.new()
	var title := Label.new()
	title.text = "Help"
	title.theme_type_variation = &"Title"
	title.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	top.add_child(title)
	var shut := CloseButton.new()
	shut.pressed.connect(close)
	top.add_child(shut)
	rows.add_child(top)

	var columns := HBoxContainer.new()
	columns.add_theme_constant_override(&"separation", UiTheme.PAD)
	columns.size_flags_vertical = Control.SIZE_EXPAND_FILL
	rows.add_child(columns)
	_column(columns, "Chat commands", _commands)
	var keys := VBoxContainer.new()
	_column(columns, "Controls", keys)
	for entry: Array in KEYS:
		keys.add_child(_entry(entry[0], entry[1]))

## `commands` as `GameConnection.commands()` gives them.
func show_commands(commands: Array) -> void:
	for command: Dictionary in commands:
		var button := Button.new()
		button.text = ("%s %s" % [command.name, command.args]).strip_edges()
		button.alignment = HORIZONTAL_ALIGNMENT_LEFT
		button.focus_mode = Control.FOCUS_NONE
		button.mouse_default_cursor_shape = Control.CURSOR_POINTING_HAND
		button.tooltip_text = "Put it in the chat line"
		button.pressed.connect(_pick.bind(command))
		_commands.add_child(button)
		_commands.add_child(_note(command.does))
		_buttons[command.name] = button

## Buttons that go straight to a named place, above the commands.
func show_places(places: PackedStringArray) -> void:
	var flow := HFlowContainer.new()
	flow.add_theme_constant_override(&"h_separation", UiTheme.TIGHT)
	flow.add_theme_constant_override(&"v_separation", UiTheme.TIGHT)
	for place: String in places:
		var button := Button.new()
		button.text = place
		button.focus_mode = Control.FOCUS_NONE
		button.mouse_default_cursor_shape = Control.CURSOR_POINTING_HAND
		button.pressed.connect(func() -> void:
			close()
			place_picked.emit(place))
		flow.add_child(button)
	_commands.add_child(_note("Go to"))
	_commands.add_child(flow)
	_commands.move_child(flow, 0)
	_commands.move_child(_commands.get_child(_commands.get_child_count() - 1), 0)

func open() -> void:
	visible = true

func close() -> void:
	visible = false

func toggle() -> void:
	visible = not visible

func covers(point: Vector2) -> bool:
	return visible and _panel.get_global_rect().has_point(point)

func command_button(name_of: String) -> Button:
	return _buttons.get(name_of)

func _pick(command: Dictionary) -> void:
	close()
	command_picked.emit(command.name + (" " if command.args != "" else ""))

func _column(parent: Control, heading: String, content: VBoxContainer) -> void:
	var column := VBoxContainer.new()
	column.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	column.add_theme_constant_override(&"separation", UiTheme.TIGHT)
	var title := Label.new()
	title.text = heading
	title.add_theme_color_override(&"font_color", UiTheme.AMBER)
	column.add_child(title)
	var scroll := ScrollContainer.new()
	scroll.horizontal_scroll_mode = ScrollContainer.SCROLL_MODE_DISABLED
	scroll.size_flags_vertical = Control.SIZE_EXPAND_FILL
	content.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	content.add_theme_constant_override(&"separation", UiTheme.TIGHT)
	scroll.add_child(content)
	column.add_child(scroll)
	parent.add_child(column)

func _entry(key: String, does: String) -> Control:
	var box := VBoxContainer.new()
	box.add_theme_constant_override(&"separation", 0)
	var name_label := Label.new()
	name_label.text = key
	box.add_child(name_label)
	box.add_child(_note(does))
	return box

func _note(text: String) -> Label:
	var label := Label.new()
	label.text = text
	label.theme_type_variation = &"Note"
	label.autowrap_mode = TextServer.AUTOWRAP_WORD_SMART
	return label

## The wheel is passed up by default even from a control that stops the mouse; it ends here.
func _on_panel_input(event: InputEvent) -> void:
	if event is InputEventMouseButton:
		_panel.accept_event()
