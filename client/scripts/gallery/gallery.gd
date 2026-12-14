extends Control
## The UI gallery (run `res://gallery.tscn` with F6): the real panels in their awkward states, with no server. One at a
## time, a state stands where the game would put it on a screen of a chosen size; all at once, they are laid out at
## actual size on a sheet that scrolls. Choosing a state again builds it afresh.

const States := preload("res://scripts/gallery/states.gd")
const StandIn := preload("res://scripts/gallery/stand_in.gd")
const UiTheme := preload("res://scripts/ui/ui_theme.gd")
const UiWindow := preload("res://scripts/ui/ui_window.gd")
const ContextMenu := preload("res://scripts/context_menu.gd")

const SCREENS := [Vector2i(1920, 1000), Vector2i(1280, 720), Vector2i(1024, 640)]
const LIST_WIDTH := 330.0
## From a window to the screen's edge in the default layout.
const MARGIN := 8.0
## What the side windows share a frame with, and so have tabs for.
const SIDE_TABS := ["inventory", "equipment", "skills"]
const BACKGROUND := Color(0.22, 0.24, 0.22)

## The states, or empty if content would not load.
var states: Array = []
var stage := SubViewport.new()
## The panel on the stage, and what holds it (its window, or the panel itself).
var shown: Control

var _source: States  # kept, or the callables in `states` would point at nothing
var _conn := StandIn.new()
var _names := ItemList.new()
var _sizes := OptionButton.new()
var _all_button := CheckButton.new()
var _single := ScrollContainer.new()
var _sheet := ScrollContainer.new()
var _flow := HFlowContainer.new()
var _menu: PanelContainer
var _sheet_menu := ContextMenu.new()

func _ready() -> void:
	theme = UiTheme.theme()
	set_anchors_and_offsets_preset(Control.PRESET_FULL_RECT)
	add_child(_conn)
	var back := ColorRect.new()
	back.color = BACKGROUND
	add_child(back)
	back.set_anchors_and_offsets_preset(Control.PRESET_FULL_RECT)

	var across := HBoxContainer.new()
	add_child(across)
	across.set_anchors_and_offsets_preset(Control.PRESET_FULL_RECT)
	across.add_child(_build_side())
	for view: ScrollContainer in [_single, _sheet]:
		view.size_flags_horizontal = Control.SIZE_EXPAND_FILL
		across.add_child(view)
	var holder := SubViewportContainer.new()
	_single.add_child(holder)
	stage.gui_embed_subwindows = true  # so that tooltips show on the stage
	holder.add_child(stage)
	var ground := ColorRect.new()
	ground.color = BACKGROUND.darkened(0.2)
	ground.mouse_filter = Control.MOUSE_FILTER_IGNORE
	stage.add_child(ground)
	ground.set_anchors_and_offsets_preset(Control.PRESET_FULL_RECT)
	_flow.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	_flow.add_theme_constant_override(&"h_separation", UiTheme.PAD)
	_flow.add_theme_constant_override(&"v_separation", UiTheme.PAD)
	_sheet.horizontal_scroll_mode = ScrollContainer.SCROLL_MODE_DISABLED
	_sheet.add_child(_flow)
	_sheet.visible = false
	add_child(_sheet_menu)
	_sheet_menu.chosen.connect(_perform)
	set_screen(0)

	var library: RefCounted = ClassDB.instantiate("ContentLibrary")
	var content := ProjectSettings.globalize_path("res://").path_join("../content")
	if library == null or not library.load(content):
		var why: String = "build client-ext first" if library == null else library.last_error()
		push_error("the gallery cannot load content: %s" % why)
		_names.add_item("No content: %s" % why)
		return
	_source = States.new(library, _conn)
	states = _source.list()
	for state: Dictionary in states:
		_names.add_item(state.name)
	if DisplayServer.get_name() != "headless":
		get_window().size = Vector2i(SCREENS[0].x + int(LIST_WIDTH) + 16, SCREENS[0].y + 16)
		get_window().move_to_center()
		_names.select(0)
		show_state(0)

func _build_side() -> Control:
	var side := VBoxContainer.new()
	side.custom_minimum_size.x = LIST_WIDTH
	_all_button.text = "All at once"
	_all_button.focus_mode = Control.FOCUS_NONE
	_all_button.toggled.connect(show_all)
	side.add_child(_all_button)
	for screen: Vector2i in SCREENS:
		_sizes.add_item("Screen %d x %d" % [screen.x, screen.y])
	_sizes.item_selected.connect(set_screen)
	side.add_child(_sizes)
	_names.size_flags_vertical = Control.SIZE_EXPAND_FILL
	_names.allow_reselect = true
	_names.item_selected.connect(func(index: int) -> void:
		_all_button.button_pressed = false
		show_state(index))
	side.add_child(_names)
	return side

func set_screen(index: int) -> void:
	stage.size = SCREENS[index]
	(stage.get_parent() as Control).custom_minimum_size = Vector2(SCREENS[index])
	(stage.get_parent() as Control).size = Vector2(SCREENS[index])
	# A window is placed by hand; the others are anchored and follow the screen by themselves.
	if shown != null and states[shown.get_meta(&"state")].has("size"):
		_place(shown, states[shown.get_meta(&"state")])

## Put one state on the stage. False if it did not build.
func show_state(index: int) -> bool:
	_clear()
	var state: Dictionary = states[index]
	var built := _build(state)
	if built.is_empty():
		return false
	shown = built[0]
	shown.set_meta(&"state", index)
	_place(shown, state)  # before it enters the tree and is filled, as the world view does
	stage.add_child(shown)
	_menu = ContextMenu.new()
	_menu.chosen.connect(_perform)
	stage.add_child(_menu)
	_connect_menu(built[1], _menu)
	var filled: Variant = built[2].call()
	return filled is bool and filled

## Lay every state out on the sheet, or go back to the stage. Returns the names of those that did not build.
func show_all(on: bool) -> PackedStringArray:
	var broken := PackedStringArray()
	_sheet.visible = on
	_single.visible = not on
	_clear()
	if not on:
		return broken
	for state: Dictionary in states:
		var built := _build(state)
		if built.is_empty():
			broken.append(state.name)
			continue
		var cell := VBoxContainer.new()
		var title := Label.new()
		title.text = state.name
		cell.add_child(title)
		var holder: Control = built[0]
		holder.size_flags_horizontal = Control.SIZE_SHRINK_BEGIN
		holder.size_flags_vertical = Control.SIZE_SHRINK_BEGIN
		cell.add_child(holder)
		_flow.add_child(cell)
		_connect_menu(built[1], _sheet_menu)
		var filled: Variant = built[2].call()
		if not (filled is bool and filled):
			broken.append(state.name)
	return broken

func _clear() -> void:
	for node: Node in [shown, _menu]:
		if node != null:
			node.queue_free()
	shown = null
	_menu = null
	_sheet_menu.close()
	for cell: Node in _flow.get_children():
		_flow.remove_child(cell)
		cell.queue_free()

## `[holder, panel, fill]`, or empty if the state could not be made.
func _build(state: Dictionary) -> Array:
	var made: Variant = state.make.call()
	if not made is Array:
		return []
	var panel: Control = made[0]
	if not state.has("size"):
		return [panel, panel, made[1]]
	return [_framed(panel, state), panel, made[1]]

## The panel in a real window frame of the state's size.
func _framed(panel: Control, state: Dictionary) -> Control:
	var size_of: Vector2 = state.size
	var holder := Control.new()
	holder.theme = UiTheme.theme()
	holder.custom_minimum_size = size_of
	var window := UiWindow.new()
	holder.add_child(window)
	window.body.add_child(panel)
	var tabs: Array = ["messages"]
	if state.place == "side":
		tabs = SIDE_TABS
	var front: String = "messages" if state.place == "chat" else str(state.name).get_slice(":", 0).to_lower()
	var titles := tabs.map(func(id: String) -> String: return id.capitalize())
	# The font is only known once the frame is in the tree.
	window.ready.connect(func() -> void:
		window.show_frame(Rect2(Vector2.ZERO, size_of), tabs, titles, front, false, false)
		panel.position = Vector2.ZERO
		panel.size = window.body.size)
	return holder

## Where the game puts it.
func _place(holder: Control, state: Dictionary) -> void:
	var screen := Vector2(stage.size)
	match state.place:
		"side":
			holder.position = screen - state.size - Vector2(MARGIN, MARGIN)
			holder.size = state.size
		"chat":
			holder.position = Vector2(MARGIN, screen.y - state.size.y - MARGIN)
			holder.size = state.size
		"middle":
			holder.set_anchors_preset(Control.PRESET_CENTER)
			holder.grow_horizontal = Control.GROW_DIRECTION_BOTH
			holder.grow_vertical = Control.GROW_DIRECTION_BOTH
		"bottom":
			holder.pin()

func _connect_menu(panel: Control, menu: PanelContainer) -> void:
	if panel.has_signal(&"chosen"):
		panel.chosen.connect(_perform)
		panel.menu_requested.connect(func(entries: Array, at: Vector2) -> void: menu.open(at, entries))

## What the world view does with a chosen entry, as far as it goes without a world.
func _perform(entry: Dictionary) -> void:
	if entry.has("run"):
		entry.run.call()
	elif entry.kind == "examine":
		print("[gallery] %s" % entry.target.examine)
