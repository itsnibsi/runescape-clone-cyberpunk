## The gallery's states (`states.gd`) laid out side by side, each under its name: for the gallery's sheet, and for the
## interface editor while the look is edited.

const States := preload("res://scripts/gallery/states.gd")
const UiTheme := preload("res://scripts/ui/ui_theme.gd")
const UiWindow := preload("res://scripts/ui/ui_window.gd")
## What the side windows share a frame with, and so have tabs for (as `world_view.gd` adds them).
const SIDE_TABS := ["inventory", "equipment", "skills", "character", "journal", "abilities"]

## A titled cell per state in `flow`; `connect_panel.call(panel)` for each. Names the states that did not build.
static func fill(flow: Container, states: Array, connect_panel := Callable()) -> PackedStringArray:
	var broken := PackedStringArray()
	for state: Dictionary in states:
		var built := build(state)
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
		flow.add_child(cell)
		if connect_panel.is_valid():
			connect_panel.call(built[1])
		var filled: Variant = built[2].call()
		if not (filled is bool and filled):
			broken.append(state.name)
	return broken

## `[holder, panel, fill]`, or empty if the state could not be made.
static func build(state: Dictionary) -> Array:
	var made: Variant = state.make.call()
	if not made is Array:
		return []
	var panel: Control = made[0]
	if state.place == "screen":
		return [_screen(panel, state), panel, made[1]]
	if not state.has("size"):
		return [panel, panel, made[1]]
	return [_framed(panel, state), panel, made[1]]

## The panel in a real window frame of the state's size.
static func _framed(panel: Control, state: Dictionary) -> Control:
	var size_of: Vector2 = state.size
	var holder := Control.new()
	holder.theme = UiTheme.theme()
	holder.custom_minimum_size = size_of
	var window := UiWindow.new()
	holder.add_child(window)
	window.body.add_child(panel)
	var tabs: Array = state.get("tabs", SIDE_TABS if state.place == "side" else ["messages"])
	var front: String = "messages" if state.place == "chat" else str(state.name).get_slice(":", 0).to_lower()
	var titles := tabs.map(func(id: String) -> String: return id.capitalize())
	# The font is only known once the frame is in the tree.
	window.ready.connect(func() -> void:
		window.show_frame(Rect2(Vector2.ZERO, size_of), tabs, titles, front, false, false)
		panel.position = Vector2.ZERO
		panel.size = window.body.size)
	return holder

## A full-screen layer (a board, a card, the combat HUD) on a canvas of the screen. On the sheet the canvas is cut to
## the state's `size` (the part worth seeing), so a sheet of them stays short; the layer's anchors do the rest.
static func _screen(panel: Control, state: Dictionary) -> Control:
	var holder := Control.new()
	holder.theme = UiTheme.theme()
	holder.clip_contents = true
	holder.custom_minimum_size = state.get("size", Vector2(States.SCREEN_SIZE))
	holder.add_child(panel)
	return holder
