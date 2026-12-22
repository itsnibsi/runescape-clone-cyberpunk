extends CanvasLayer
## The editor's frame round the viewport: menus and tools on top, the tool's options under them, the panel docks at
## the sides and the status bar at the foot.

const UiTheme := preload("res://scripts/ui/ui_theme.gd")
const Kit := preload("res://scripts/editor/ui_kit.gd")

const LEFT_WIDTH := 264
const RIGHT_WIDTH := 252
const HOTBAR := 9

## The tools in key order: id, name, what it does.
const TOOLS := [["select", "Select", "Choose, move and change things"], ["place", "Place", "Put down what is picked"],
	["wall", "Wall", "Runs, rooms and doors"], ["ground", "Ground", "Paint surfaces"], ["height", "Height", "Shape hills"],
	["people", "People", "People, items and the spawn"], ["zone", "Zone", "Safe zones"], ["measure", "Measure", "Lengths"]]

## The editor (`editor_mode.gd`).
var mode: Node3D
var left: VBoxContainer
var right: VBoxContainer
## Where the stage list goes.
var stage_slot: HBoxContainer

var _root := Control.new()
var _tool_row: HBoxContainer
var _options: PanelContainer
var _hint: Label
var _cursor: Label
var _unsaved: Label
var _history: Label
var _message: Label
var _hotbar: HBoxContainer
var _level: Label
var _mirror: Button
var _axes: OptionButton
var _left_panel: PanelContainer
var _right_panel: PanelContainer
var _top: PanelContainer
var _foot: PanelContainer
var _menus := {}  # name -> PopupMenu
var _actions := {}  # menu item id -> Callable
var _message_left := 0.0

func _init(editor: Node3D) -> void:
	mode = editor
	layer = 20

func _ready() -> void:
	_root.theme = UiTheme.theme()
	_root.set_anchors_preset(Control.PRESET_FULL_RECT)
	_root.mouse_filter = Control.MOUSE_FILTER_IGNORE
	add_child(_root)
	var column := _box(VBoxContainer.new(), 0)
	column.set_anchors_preset(Control.PRESET_FULL_RECT)
	_root.add_child(column)
	_top = _panel(column)
	_build_top(_top)
	_options = _panel(column)
	var middle := _box(HBoxContainer.new(), 0)
	middle.size_flags_vertical = Control.SIZE_EXPAND_FILL
	column.add_child(middle)
	_left_panel = _dock(middle, LEFT_WIDTH)
	left = _left_panel.get_child(0).get_child(0)
	var gap := Control.new()
	gap.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	gap.mouse_filter = Control.MOUSE_FILTER_IGNORE
	middle.add_child(gap)
	_right_panel = _dock(middle, RIGHT_WIDTH)
	right = _right_panel.get_child(0).get_child(0)
	_foot = _panel(column)
	_build_foot(_foot)

func _box(container: BoxContainer, separation := UiTheme.GAP) -> BoxContainer:
	container.add_theme_constant_override(&"separation", separation)
	container.mouse_filter = Control.MOUSE_FILTER_IGNORE
	return container

func _panel(parent: Control) -> PanelContainer:
	var made := PanelContainer.new()
	var style := StyleBoxFlat.new()
	style.bg_color = Color(UiTheme.BEZEL_MID, 0.95)
	style.border_color = UiTheme.STEEL
	style.set_border_width_all(1)
	style.set_content_margin_all(UiTheme.TIGHT)
	made.add_theme_stylebox_override(&"panel", style)
	parent.add_child(made)
	return made

func _dock(parent: Control, width: int) -> PanelContainer:
	var made := _panel(parent)
	made.custom_minimum_size.x = width
	made.add_theme_stylebox_override(&"panel", StyleBoxEmpty.new())
	# The docks scroll when the window is too short for them, rather than push the status bar off it.
	var scroll := ScrollContainer.new()
	scroll.horizontal_scroll_mode = ScrollContainer.SCROLL_MODE_DISABLED
	made.add_child(scroll)
	var column := VBoxContainer.new()
	column.add_theme_constant_override(&"separation", UiTheme.TIGHT)
	column.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	column.size_flags_vertical = Control.SIZE_EXPAND_FILL
	scroll.add_child(column)
	return made

func _build_top(panel: PanelContainer) -> void:
	var row := HFlowContainer.new()
	row.add_theme_constant_override(&"h_separation", UiTheme.GAP)
	panel.add_child(row)
	var menus := HBoxContainer.new()
	menus.add_theme_constant_override(&"separation", 1)
	row.add_child(menus)
	for name: String in ["File", "Edit", "View"]:
		var button := MenuButton.new()
		button.text = name
		button.flat = false
		button.focus_mode = Control.FOCUS_NONE
		menus.add_child(button)
		var popup := button.get_popup()
		popup.theme = UiTheme.theme()
		popup.id_pressed.connect(func(id: int) -> void: _actions[id].call())
		popup.about_to_popup.connect(mode.menus_opening)
		_menus[name] = popup
	_tool_row = Kit.segment(TOOLS.map(func(t: Array) -> Array:
		return [t[0], "%d %s" % [TOOLS.find(t) + 1, t[1]], "%s (%d)" % [t[2], TOOLS.find(t) + 1]]), mode.state.tool, mode.state.set_tool)
	row.add_child(_tool_row)
	var mirror := HBoxContainer.new()
	row.add_child(mirror)
	_mirror = Kit.button("Mirror (M)", "Edit both sides of an axis at once.  Shift+M moves the axis.", mode.toggle_mirror, true)
	mirror.add_child(_mirror)
	_axes = OptionButton.new()
	_axes.focus_mode = Control.FOCUS_NONE
	for choice: Array in [["East-west", 1], ["North-south", 2], ["Both", 3]]:
		_axes.add_item(choice[0], choice[1])
	_axes.item_selected.connect(func(index: int) -> void: mode.set_axes(_axes.get_item_id(index)))
	mirror.add_child(_axes)
	stage_slot = HBoxContainer.new()
	row.add_child(stage_slot)
	var level := HBoxContainer.new()
	row.add_child(level)
	level.add_child(Kit.button("-", "Level below (PageDown)", func() -> void: mode.state.set_level(mode.state.level - 1)))
	_level = Kit.label("Level 0", UiTheme.TEXT)
	level.add_child(_level)
	level.add_child(Kit.button("+", "Level above (PageUp)", func() -> void: mode.state.set_level(mode.state.level + 1)))
	var run := HBoxContainer.new()
	row.add_child(run)
	run.add_child(Kit.button("Play (F5)", "Save, reload the server and stand under the cursor", mode.play))
	run.add_child(Kit.button("Exit (F4)", "Back to the game; the document is kept", mode.leave))

func _build_foot(panel: PanelContainer) -> void:
	var column := VBoxContainer.new()
	column.add_theme_constant_override(&"separation", UiTheme.TIGHT)
	panel.add_child(column)
	var line := HBoxContainer.new()
	column.add_child(line)
	_hint = _status(line, UiTheme.TEXT, true)
	_message = _status(line, UiTheme.AMBER, true)
	_message.horizontal_alignment = HORIZONTAL_ALIGNMENT_RIGHT
	var row := HBoxContainer.new()
	row.add_theme_constant_override(&"separation", UiTheme.PAD)
	column.add_child(row)
	_hotbar = HBoxContainer.new()
	_hotbar.add_theme_constant_override(&"separation", 1)
	row.add_child(_hotbar)
	_cursor = _status(row, UiTheme.DIM, true)
	_unsaved = _status(row, UiTheme.DIM, false)
	_history = _status(row, UiTheme.DIM, false)

func _status(parent: Control, color: Color, expand: bool) -> Label:
	var made := Kit.label("", color)
	if expand:
		made.size_flags_horizontal = Control.SIZE_EXPAND_FILL
		made.text_overrun_behavior = TextServer.OVERRUN_TRIM_ELLIPSIS
		made.clip_text = true
	parent.add_child(made)
	return made

## Add `label` to the File, Edit or View menu. `checked` (returning a bool) makes it a tick.
func add_menu_item(menu: String, label: String, action: Callable, checked := Callable()) -> void:
	var popup: PopupMenu = _menus[menu]
	var id := _actions.size()
	_actions[id] = action
	if checked.is_valid():
		popup.add_check_item(label, id)
		popup.set_item_metadata(popup.get_item_index(id), checked)
	else:
		popup.add_item(label, id)

func tick_menus() -> void:
	for popup: PopupMenu in _menus.values():
		for i in popup.item_count:
			var checked: Variant = popup.get_item_metadata(i)
			if checked is Callable:
				popup.set_item_checked(i, (checked as Callable).call())

func show_tool(tool: String, options: Control) -> void:
	Kit.choose(_tool_row, tool)
	for child in _options.get_children():
		_options.remove_child(child)
	_options.add_child(options)

func show_hint(text: String) -> void:
	_hint.text = text
	_hint.tooltip_text = text

func say(text: String, bad := false) -> void:
	_message.text = text
	_message.tooltip_text = text
	_message.add_theme_color_override(&"font_color", UiTheme.WORSE if bad else UiTheme.AMBER)
	_message_left = 8.0

func message() -> String:
	return _message.text

func show_cursor(text: String) -> void:
	_cursor.text = text

func show_document(unsaved: int, problems: int, undo_label: String) -> void:
	_unsaved.text = ("%d unsaved" % unsaved if unsaved > 0 else "Saved") + ("  |  %d problems" % problems if problems > 0 else "")
	_unsaved.add_theme_color_override(&"font_color", UiTheme.WORSE if problems > 0 else (UiTheme.AMBER if unsaved > 0 else UiTheme.DIM))
	_history.text = "Undo: " + undo_label if not undo_label.is_empty() else ""

func show_level(level: int) -> void:
	_level.text = "Level %d" % level

func show_mirror(on: bool, axes: int) -> void:
	_mirror.set_pressed_no_signal(on)
	_axes.select(_axes.get_item_index(axes))

## The recent brushes, as `[text, tip]`.
func show_hotbar(slots: Array) -> void:
	for child in _hotbar.get_children():
		_hotbar.remove_child(child)
		child.queue_free()
	for i in slots.size():
		var called := String(slots[i][0])
		if called.length() > 11:
			called = called.left(10).strip_edges() + "…"
		var button := Kit.button("%d %s" % [i + 1, called], "%s (Shift+%d)" % [slots[i][1], i + 1],
			func() -> void: mode.use_slot(i))
		button.add_theme_font_size_override(&"font_size", UiTheme.FONT_SMALL)
		_hotbar.add_child(button)

func toggle_panels() -> void:
	var show := not _left_panel.visible
	for panel: Control in [_left_panel, _right_panel, _top, _options, _foot]:
		panel.visible = show

## A yes-or-no question; `yes` is called on yes.
func confirm(text: String, ok_text: String, yes: Callable) -> void:
	var dialog := ConfirmationDialog.new()
	dialog.theme = UiTheme.theme()
	dialog.dialog_text = text
	dialog.ok_button_text = ok_text
	dialog.confirmed.connect(yes)
	dialog.confirmed.connect(dialog.queue_free)
	dialog.canceled.connect(dialog.queue_free)
	add_child(dialog)
	dialog.popup_centered()

func _process(delta: float) -> void:
	if _message_left > 0.0:
		_message_left -= delta
		if _message_left <= 0.0:
			_message.text = ""
