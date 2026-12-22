extends Control
## The UI gallery: the real panels in their awkward states, with no server.

const States := preload("res://scripts/gallery/states.gd")
const StandIn := preload("res://scripts/gallery/stand_in.gd")
const SECOND := "--theme=second"
const UiTheme := preload("res://scripts/ui/ui_theme.gd")
const UiWatch := preload("res://scripts/ui/ui_watch.gd")
const SecondTheme := preload("res://scripts/gallery/second_theme.gd")
const SkillBook := preload("res://scripts/ui/skill_book.gd")
const UiWindow := preload("res://scripts/ui/ui_window.gd")
const ContextMenu := preload("res://scripts/context_menu.gd")
const Accessibility := preload("res://scripts/ui/accessibility.gd")

## The gallery's stage. The Jig **UI** tab (`addons/jig/ui_atlas.gd`) is its front end: it starts this scene in the
## embedded game window and sends it commands over the debugger channel (`addons/jig/gallery_model.gd`). Run on its
## own (F6) it shows them all. One at a time, a state stands where the game would put it on the 1920 x 1080
## screen; all at once, they are laid out at actual size on a sheet that scrolls. Choosing a state again builds it afresh.

const GalleryModel := preload("res://addons/jig/gallery_model.gd")

## The one supported screen until 1.0.
const SCREEN := Vector2i(1920, 1080)
## From a window to the screen's edge in the default layout.
const MARGIN := 8.0
## What the side windows share a frame with, and so have tabs for (as `world_view.gd` adds them).
const SIDE_TABS := ["inventory", "equipment", "skills", "character", "journal", "abilities"]
const BACKGROUND := Color(0.2, 0.2, 0.2)

## The states, or empty if content would not load.
var states: Array = []
## Where a single state stands: a canvas as big as the window (the whole 1920 x 1080 screen for the dialogue), scaled down
## only when the state is too big for it. `_fit_stage` places the state on it.
var stage := Control.new()
## The panel on the stage, and what holds it (its window, or the panel itself).
var shown: Control

var _source: States  # kept, or the callables in `states` would point at nothing
var _conn := StandIn.new()
var _caption := Label.new()
var _single := Control.new()
var _sheet := ScrollContainer.new()
var _flow := HFlowContainer.new()
var _menu: PanelContainer
var _sheet_menu := ContextMenu.new()
var _stepping := false

## Before anything is made, so that all of it wears the test look.
func _init() -> void:
	if SECOND in OS.get_cmdline_user_args():
		UiTheme.use(SecondTheme.files(), "second")

func _ready() -> void:
	theme = UiTheme.theme()
	set_anchors_and_offsets_preset(Control.PRESET_FULL_RECT)
	add_child(_conn)
	var back := ColorRect.new()
	back.color = BACKGROUND
	add_child(back)
	back.set_anchors_and_offsets_preset(Control.PRESET_FULL_RECT)
	_single.set_anchors_and_offsets_preset(Control.PRESET_FULL_RECT)
	add_child(_single)
	_single.clip_contents = true
	_single.resized.connect(_fit_stage)
	stage.size = Vector2(SCREEN)
	stage.clip_contents = true
	_single.add_child(stage)
	_fit_stage()
	var ground := ColorRect.new()  # the screen's own extent, so its edges can be seen
	ground.color = BACKGROUND.darkened(0.2)
	ground.mouse_filter = Control.MOUSE_FILTER_IGNORE
	stage.add_child(ground)
	ground.set_anchors_and_offsets_preset(Control.PRESET_FULL_RECT)
	_caption.position = Vector2(MARGIN, MARGIN)
	_caption.mouse_filter = Control.MOUSE_FILTER_IGNORE
	_caption.add_theme_color_override(&"font_color", UiTheme.AMBER)
	add_child(_caption)
	_flow.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	_flow.add_theme_constant_override(&"h_separation", UiTheme.PAD)
	_flow.add_theme_constant_override(&"v_separation", UiTheme.PAD)
	_sheet.set_anchors_and_offsets_preset(Control.PRESET_FULL_RECT)
	_sheet.add_child(_flow)  # wraps to the window's width; scrolls sideways only for a cell wider than it
	_sheet.visible = false
	add_child(_sheet)
	add_child(_sheet_menu)
	_sheet_menu.chosen.connect(_perform)

	var library: RefCounted = ClassDB.instantiate("ContentLibrary")
	var content := ProjectSettings.globalize_path("res://").path_join("../content")
	if library == null or not library.load(content):
		var why: String = "build client-ext first" if library == null else library.last_error()
		push_error("the gallery cannot load content: %s" % why)
		_caption.text = "No content: %s" % why
		return
	SkillBook.load_from(library)
	var watch := UiWatch.new()  # what is on the stage follows `content/ui`
	watch.reloaded.connect(func(wrong: String) -> void:
		if not wrong.is_empty():
			push_warning("content/ui: " + wrong))
	if SECOND in OS.get_cmdline_user_args():
		watch.free()  # that look is not in the files
	else:
		add_child(watch)
	_source = States.new(library, _conn)
	states = _source.list()
	if EngineDebugger.is_active():
		EngineDebugger.register_message_capture(GalleryModel.CHANNEL, _on_message)
		EngineDebugger.send_message(GalleryModel.message(GalleryModel.REP_STATES),
			[states.map(func(s: Dictionary) -> String: return s.name)])
	elif DisplayServer.get_name() != "headless":
		show_all(true)  # opened by itself there is no list to pick from

## A state is shown at actual size, centred in the window; one that does not fit is shrunk to. A layer (a board, a card)
## shows only the part of the screen worth seeing (its crop); the dialogue is pinned to the foot of the whole screen, so it
## is the one that gets the full 1920 x 1080 stage.
func _fit_stage() -> void:
	if _single.size.x <= 0.0 or _single.size.y <= 0.0:
		return
	var layer := _is_layer()
	var content := Vector2(SCREEN) if layer or shown == null else _content_size()
	var fit := minf(minf(_single.size.x / content.x, _single.size.y / content.y), 1.0)
	stage.scale = Vector2(fit, fit)
	if layer:
		stage.size = Vector2(SCREEN)
		stage.position = ((_single.size - Vector2(SCREEN) * fit) / 2.0).floor()
		return
	stage.size = _single.size / fit
	stage.position = Vector2.ZERO
	if shown != null:
		shown.position = ((stage.size - content) / 2.0).floor().max(Vector2.ZERO)

func _is_layer() -> bool:
	return shown != null and states[shown.get_meta(&"state")].place == "bottom"

## What the shown state takes up: its window's size, or the panel's own.
func _content_size() -> Vector2:
	var state: Dictionary = states[shown.get_meta(&"state")]
	return state.size if state.has("size") else shown.get_combined_minimum_size().max(Vector2.ONE)

## A command from the Jig tab. `command` is what follows `jig_gallery:`. True so the debugger knows it was taken.
func _on_message(command: String, data: Array) -> bool:
	match command:
		GalleryModel.CMD_STATE:
			show_named(str(data[0]))
		GalleryModel.CMD_ALL:
			_report_broken(show_all(true))
		GalleryModel.CMD_RESTART:
			if _sheet.visible:
				_report_broken(show_all(true))
			elif shown != null:
				show_state(shown.get_meta(&"state"))
			_send(GalleryModel.REP_RESTARTED, [_caption.text])
		GalleryModel.CMD_PAUSE:
			get_tree().paused = bool(data[0])
		GalleryModel.CMD_STEP:
			_step()
		GalleryModel.CMD_SPEED:
			Engine.time_scale = float(data[0])
		GalleryModel.CMD_REDUCED:
			Accessibility.reduced_motion = bool(data[0])
		GalleryModel.CMD_SHEET:
			_sheet_and_report(str(data[0]))
		_:
			return false
	return true

func _send(report: String, data: Array) -> void:
	if EngineDebugger.is_active():
		EngineDebugger.send_message(GalleryModel.message(report), data)

func _report_broken(broken: PackedStringArray) -> void:
	if EngineDebugger.is_active():
		EngineDebugger.send_message(GalleryModel.message(GalleryModel.REP_BROKEN), [Array(broken)])

func show_named(state_name: String) -> bool:
	for index in states.size():
		if states[index].name == state_name:
			show_all(false)
			return show_state(index)
	return false

## One frame at a time while paused.
func _step() -> void:
	if _stepping:
		return
	_stepping = true
	var was := get_tree().paused
	get_tree().paused = false
	await get_tree().process_frame
	get_tree().paused = was
	_stepping = false

func _sheet_and_report(path: String) -> void:
	var ok: bool = await export_sheet(path)
	if EngineDebugger.is_active():
		EngineDebugger.send_message(GalleryModel.message(GalleryModel.REP_SHEET), [path, ok])
		_report_broken(sheet_broken)

## The states that did not build in the last `export_sheet`.
var sheet_broken := PackedStringArray()

## Every state, one PNG: what the sheet shows, on a viewport as tall as it needs. True if it was saved and every state built.
func export_sheet(path: String) -> bool:
	var port := SubViewport.new()
	port.size = Vector2i(SCREEN.x, 64)
	port.transparent_bg = false
	port.render_target_update_mode = SubViewport.UPDATE_ALWAYS
	port.gui_embed_subwindows = true
	var ground := ColorRect.new()
	ground.color = BACKGROUND
	port.add_child(ground)
	ground.set_anchors_and_offsets_preset(Control.PRESET_FULL_RECT)
	var flow := HFlowContainer.new()
	flow.theme = UiTheme.theme()
	flow.custom_minimum_size.x = SCREEN.x - 16
	flow.add_theme_constant_override(&"h_separation", UiTheme.PAD)
	flow.add_theme_constant_override(&"v_separation", UiTheme.PAD)
	flow.position = Vector2(8, 8)
	port.add_child(flow)
	add_child(port)
	sheet_broken = _fill_cells(flow, null)
	for i in 3:
		await get_tree().process_frame
	port.size = Vector2i(SCREEN.x, mini(int(flow.get_combined_minimum_size().y) + 16, 16384))
	for i in 3:
		await get_tree().process_frame
	var saved := port.get_texture().get_image().save_png(path) == OK
	port.queue_free()
	return saved and sheet_broken.is_empty()

## Put one state on the stage. False if it did not build.
func show_state(index: int) -> bool:
	_clear()
	var state: Dictionary = states[index]
	var built := _build(state)
	if built.is_empty():
		return false
	_caption.text = state.name
	shown = built[0]
	shown.set_meta(&"state", index)
	_place(shown, state)  # before it enters the tree and is filled, as the world view does
	stage.add_child(shown)
	_menu = ContextMenu.new()
	_menu.chosen.connect(_perform)
	stage.add_child(_menu)
	_connect_menu(built[1], _menu)
	var filled: Variant = built[2].call()
	_fit_stage()
	_fit_stage.call_deferred()  # sizes settle a frame after the panel is filled
	return filled is bool and filled

## Lay every state out on the sheet, or go back to the stage. Returns the names of those that did not build.
func show_all(on: bool) -> PackedStringArray:
	_sheet.visible = on
	_single.visible = not on
	_clear()
	if not on:
		return PackedStringArray()
	_caption.text = "All at once"
	return _fill_cells(_flow, _sheet_menu)

## A titled cell per state in `flow`. Names the states that did not build.
func _fill_cells(flow: Container, menu: PanelContainer) -> PackedStringArray:
	var broken := PackedStringArray()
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
		flow.add_child(cell)
		if menu != null:
			_connect_menu(built[1], menu)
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
	if state.place == "screen":
		return [_screen(panel, state), panel, made[1]]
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
func _screen(panel: Control, state: Dictionary) -> Control:
	var holder := Control.new()
	holder.theme = UiTheme.theme()
	holder.clip_contents = true
	holder.custom_minimum_size = state.get("size", Vector2(SCREEN))
	holder.add_child(panel)
	return holder

## A layer fills the screen (the dialogue pins itself to its foot); anything else keeps its own size and is centred by `_fit_stage`.
func _place(holder: Control, state: Dictionary) -> void:
	if state.place == "bottom":
		return holder.pin()  # the dialogue sits across the foot of the screen
	holder.set_anchors_preset(Control.PRESET_TOP_LEFT)
	holder.position = Vector2.ZERO
	holder.size = state.size if state.has("size") else Vector2.ZERO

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
