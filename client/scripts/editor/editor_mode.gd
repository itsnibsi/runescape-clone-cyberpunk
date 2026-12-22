extends Node3D
## The map editor as a mode of the game (developer builds): `F4` in the world. It owns the document, the camera, the
## view of the document, the tools and the frame round them, and takes all input while it is on. The game goes on
## behind it: the server keeps running and hears of the edits when they are saved.

const TileSpace := preload("res://scripts/tile_space.gd")
const AreaLook := preload("res://scripts/area_look.gd")
const Grid := preload("res://scripts/editor/grid_math.gd")
const State := preload("res://scripts/editor/editor_state.gd")
const EditorCamera := preload("res://scripts/editor/editor_camera.gd")
const EditView := preload("res://scripts/editor/edit_view.gd")
const Gizmos := preload("res://scripts/editor/gizmos.gd")
const GridLines := preload("res://scripts/editor/grid_lines.gd")
const Shell := preload("res://scripts/editor/shell.gd")
const Underlay := preload("res://scripts/editor/underlay.gd")
const Dialogs := preload("res://scripts/editor/panels/dialogs.gd")
const Modal := preload("res://scripts/editor/panels/modal.gd")
const Palette := preload("res://scripts/editor/panels/palette_panel.gd")
const Stamps := preload("res://scripts/editor/panels/stamps_panel.gd")
const Inspector := preload("res://scripts/editor/panels/inspector_panel.gd")
const Problems := preload("res://scripts/editor/panels/problems_panel.gd")
const Maps := preload("res://scripts/editor/panels/maps_panel.gd")
const StageList := preload("res://scripts/editor/panels/stage_list.gd")
const Layers := preload("res://scripts/editor/panels/layers_panel.gd")
const CommandPalette := preload("res://scripts/editor/panels/command_palette.gd")
const Kit := preload("res://scripts/editor/ui_kit.gd")
const TOOL_SCRIPTS := {
	"select": preload("res://scripts/editor/tools/select.gd"), "place": preload("res://scripts/editor/tools/place.gd"),
	"wall": preload("res://scripts/editor/tools/wall.gd"), "ground": preload("res://scripts/editor/tools/ground.gd"),
	"height": preload("res://scripts/editor/tools/height.gd"), "people": preload("res://scripts/editor/tools/people.gd"),
	"zone": preload("res://scripts/editor/tools/zone.gd"), "measure": preload("res://scripts/editor/tools/measure.gd"),
	"scatter": preload("res://scripts/editor/tools/scatter.gd"),
}
## Where the mirror axis and reference image of each square are kept; `--editor-settings=` overrides.
const SETTINGS := "res://areas/editor.json"
const RELOAD_TIMEOUT := 5.0
## A click this many pixels beside a thing still finds it.
const NEAR_PX := 5.0
const PROBLEM_DELAY := 0.25
const GRID_REACH := 40
const DRAG_PIXELS := 6.0
## More selected than this are outlined together.
const MANY := 60

var active := false
var state: State
var doc: Object
var view: EditView
var camera: EditorCamera
var shell: Shell
var gizmos: Gizmos
var underlay: Underlay
var tools := {}
var choices: PopupMenu  # what is under the pointer, to choose from
var _tag: Label
var palette: Palette
var _inspector: Inspector
var _side: TabContainer
var problems_panel: Problems
var dialogs: Node

## The tile under the pointer, the exact point there in tiles, and whether the pointer is over the ground at all.
var cursor := Vector2i.ZERO
var point := Vector2.ZERO
var cursor_ok := false
## The brush size, the line width; rectangles filled or outline; quarter turns of what is held.
var size := 1
var filled := true
var turns := 0
var mirror_axes := 0
var axis2 := Vector2i.ZERO

var _world: Node3D
var _opened := false
var _grid: Gizmos  # the overlays
var _lines: GridLines
var _marks: Gizmos  # the mirror line, problems and overlays
var _draw_due := true
var _grid_due := true
var _grid_at := Vector2i.MAX
var _pressed := false
var _hover_screen := Vector2.ZERO
## False from an edit until the pointer moves: what it is over is worked out anew then, not in the same frame.
var hovering := true
var _erase_held := false
var _axes_choice := 1
var _picking_axis := false
var _sent_mirror := [-1, Vector2i.ZERO]
var _problems: Array = []
var _problem_wait := 0.0
var _overlay := 0  # 0 none, 1 blocked and walls, 2 heights
var _hotbar: Array = []
var _clipboard := {}
var _play_to: Array = []  # [tile, level] to stand on once the save has been reread
var _pending_reload := Callable()
var _reload_left := 0.0
var _saved_since_entry := false
var _settings := {"squares": {}}
var _hidden: Array = []  # game nodes hidden while editing, to show again
var _work_light := true
var _left_with_heights := false
var _filled_checks: Array = []

func _init(world: Node3D) -> void:
	_world = world

# ---- opening, entering, leaving ----

## The Rust document over `content_dir`, or null (the reason printed) if the extension is stale or the content broken.
func _open_document(content_dir: String) -> Object:
	if not ClassDB.class_exists("MapDocument"):
		push_error("editor: the client extension has no MapDocument; build it (`studio build`)")
		return null
	var made: Object = ClassDB.instantiate("MapDocument")
	if made.open(content_dir):
		return made
	push_error("editor: %s" % made.last_error())
	return null

func _open() -> bool:
	var content: String = _world.content_path()
	doc = _open_document(content)
	if doc == null:
		return false
	state = State.new()
	state.doc = doc
	state.library = _world._library
	state.content_dir = content
	state.reload_server = reload_server
	state.layers.define = definition
	view = EditView.new()
	view.library = _world._library
	view.doc = doc
	view.state = state
	add_child(view)
	camera = EditorCamera.new()
	add_child(camera)
	gizmos = Gizmos.new()
	_grid = Gizmos.new()
	_marks = Gizmos.new()
	for drawn: Gizmos in [_grid, _marks, gizmos]:
		add_child(drawn)
	_lines = GridLines.new(_grid_color)
	add_child(_lines)
	view.reshaped.connect(_lines.touch)
	underlay = Underlay.new(content.path_join("..").simplify_path())
	underlay.changed.connect(_keep_square_settings)
	add_child(underlay)
	_load_settings()
	shell = Shell.new(self)
	add_child(shell)
	_tag = Label.new()
	_tag.mouse_filter = Control.MOUSE_FILTER_IGNORE
	_tag.add_theme_color_override("font_outline_color", Color(0, 0, 0, 0.85))
	_tag.add_theme_constant_override("outline_size", 6)
	shell.add_child(_tag)
	shell.move_child(_tag, 0)  # under the panels
	choices = PopupMenu.new()
	shell.add_child(choices)
	choices.id_focused.connect(func(_id: int) -> void: _draw_due = true)
	choices.popup_hide.connect(func() -> void: _draw_due = true)
	choices.index_pressed.connect(func(index: int) -> void:
		state.set_selection(PackedInt64Array([choices.get_item_metadata(index)])))
	state.add_menu_item = shell.add_menu_item
	for name: String in TOOL_SCRIPTS:
		tools[name] = TOOL_SCRIPTS[name].new(self)
	# Before the panels, so that it hangs off the editor rather than off whichever panel asks for it first.
	dialogs = Dialogs.for_state(state, self)
	dialogs.saved.connect(_on_saved)
	_add_panels()
	_add_menus()
	_listen()
	state.tool = "select"
	_show_tool()
	_refresh_document()
	_opened = true
	state.say("Map editor")
	return true

func _add_panels() -> void:
	palette = Palette.new()
	palette.size_flags_vertical = Control.SIZE_EXPAND_FILL
	var shelves := _tabs(shell.left)
	shelves.size_flags_vertical = Control.SIZE_EXPAND_FILL
	_shelve(shelves, palette, "Palette")
	var lists := _argument("--editor-lists=")
	if lists.is_empty():
		palette.setup(state)
	else:
		palette.setup(state, lists)
	var stamps := Stamps.new()
	_shelve(shelves, stamps, "Stamps")
	var stamp_dir := _argument("--editor-stamps=")
	if stamp_dir.is_empty():
		stamps.setup(state)
	else:
		stamps.setup(state, stamp_dir)
	var inspector := Inspector.new()
	inspector.size_flags_vertical = Control.SIZE_EXPAND_FILL
	inspector.custom_minimum_size.y = 200
	shell.right.add_child(inspector)
	inspector.setup(state)
	_inspector = inspector
	var tabs := _tabs(shell.right)
	tabs.custom_minimum_size.y = 200
	tabs.size_flags_vertical = Control.SIZE_EXPAND_FILL
	_side = tabs
	problems_panel = Problems.new()
	_shelve(tabs, problems_panel, "Problems")
	problems_panel.names = func(key: String) -> String: return definition(key).get("name", "")
	problems_panel.setup(state)
	var maps := Maps.new()
	_shelve(tabs, maps, "Map")
	maps.setup(state)
	var layers := Layers.new()
	_shelve(tabs, layers, "Layers")
	layers.setup(state, layer_counts)
	state.layers.changed.connect(func() -> void:
		view.apply_layers()
		state.set_selection(touchable(state.selection))
		var off: int = state.layers.hidden.size() + state.layers.locked.size()
		tabs.set_tab_title(layers.get_index(), "Layers (%d)" % off if off > 0 else "Layers"))
	var stage := StageList.new()
	shell.stage_slot.add_child(stage)
	stage.setup(state)
	stage.stage_changed.connect(func(var_name: String, value: Variant) -> void:
		state.set_stage({} if var_name.is_empty() or value == null else {"var": var_name, "value": int(value)}))

func _tabs(dock: Control) -> TabContainer:
	var tabs := TabContainer.new()
	tabs.tab_focus_mode = Control.FOCUS_NONE
	dock.add_child(tabs)
	return tabs

## Put `panel` on a tab, which then says its name for it.
func _shelve(tabs: TabContainer, panel: PanelContainer, title: String) -> void:
	panel.name = title
	(panel.get_child(0).get_child(0) as Control).visible = false
	tabs.add_child(panel)

## How many things of each layer are drawn around here, on this level.
func layer_counts() -> Dictionary:
	var counts := {}
	for entry: Dictionary in view.entries_on(state.level):
		var layer: String = state.layers.of(entry.key)
		counts[layer] = counts.get(layer, 0) + 1
	return counts

## Those of `uids` that are neither hidden nor locked.
func touchable(uids: PackedInt64Array) -> PackedInt64Array:
	if state.layers.hidden.is_empty() and state.layers.locked.is_empty():
		return uids
	var out := PackedInt64Array()
	for uid in uids:
		if state.layers.touchable(doc.entry(uid).get("key", "")):
			out.append(uid)
	return out

## Everything there is to do, by name: the menus, the tools, what can be placed, and going to a tile.
func open_commands() -> void:
	CommandPalette.open(shell, [_find_places, _find_commands, _find_things])

func _find_places(query: String) -> Array:
	var numbers := RegEx.create_from_string("^(-?\\d+)[ ,]+(-?\\d+)$").search(query)
	if numbers == null:
		return []
	var tile := Vector2i(numbers.get_string(1).to_int(), numbers.get_string(2).to_int())
	return [{"text": "Go to tile %d, %d" % [tile.x, tile.y], "note": "level %d" % state.level, "score": 0,
		"run": func() -> void: state.fly_to(tile, state.level)}]

func _find_commands(query: String) -> Array:
	var out := []
	for command: Dictionary in shell.commands():
		var score := CommandPalette.score(query, command.text, command.note)
		if score >= 0:
			out.append(command.merged({"score": score}))
	return out

func _find_things(query: String) -> Array:
	var out := []
	if query.is_empty():
		return out
	for entry: Dictionary in palette.catalogue.search(query).slice(0, 40):
		out.append({"text": "Place " + palette.label_of(entry), "note": entry.key,
			"score": CommandPalette.score(query, entry.name, entry.key + " " + entry.category) + 1, "run": palette.pick.bind(entry)})
	return out

## Go from one problem to the next, errors first.
func next_problem() -> void:
	problems_panel.next()

func _add_menus() -> void:
	var add := shell.add_menu_item
	add.call("File", "Save and reload (Ctrl+S)", save)
	add.call("File", "Play from the cursor (F5)", play)
	add.call("File", "New region...", func() -> void:
		var at := Grid.square_of(Vector2i(camera.focus_tile().floor()), state.level)
		dialogs.new_region(Rect2i(at.x, at.y, 1, 1), state.level))
	add.call("File", "Leave the editor (F4)", leave)
	add.call("Edit", "Find a command or a thing (Ctrl+P)", open_commands)
	add.call("Edit", "Undo (Ctrl+Z)", func() -> void: state.undo())
	add.call("Edit", "Redo (Ctrl+Y)", func() -> void: state.redo())
	add.call("Edit", "Cut (Ctrl+X)", cut)
	add.call("Edit", "Copy (Ctrl+C)", copy)
	add.call("Edit", "Paste (Ctrl+V)", paste)
	add.call("Edit", "Duplicate (Ctrl+D)", duplicate_selection)
	add.call("Edit", "Reflect across the axis (Shift+F)", reflect)
	add.call("Edit", "Turn left (R)", turn.bind(1))
	add.call("Edit", "Delete (Del)", delete_selection)
	add.call("Edit", "Save selection as stamp (Ctrl+G)", func() -> void: state.stamp_requested.emit())
	add.call("Edit", "Create this square on this level (Ctrl+N)", new_square)
	add.call("Edit", "Its definition, in the data editor (F6)", edit_definition)
	add.call("View", "Top-down (T)", func() -> void: camera.toggle_top(), func() -> bool: return camera.top)
	add.call("View", "Lower walls", func() -> void: set_lower_walls(not view.lower_walls), func() -> bool: return view.lower_walls)
	add.call("View", "Work light", func() -> void: set_work_light(not _work_light), func() -> bool: return _work_light)
	add.call("View", "Overlays: blocked, walls, heights (O)", cycle_overlay)
	add.call("View", "Reference image...", func() -> void: underlay.open_window(shell))
	add.call("View", "Frame the selection (Home)", frame_selection)
	add.call("View", "Next problem (F8)", next_problem)
	add.call("View", "Show and unlock every layer", func() -> void: state.layers.reset())
	add.call("View", "Hide panels (F11)", shell.toggle_panels)

func menus_opening() -> void:
	shell.tick_menus()

func _listen() -> void:
	state.document_changed.connect(_on_document_changed)
	state.selection_changed.connect(func(_uids: PackedInt64Array) -> void: _draw_due = true)
	state.tool_changed.connect(func(_tool: String) -> void:
		for tool: Object in tools.values():
			tool.cancel()
		_show_tool())
	state.brush_changed.connect(_on_brush)
	state.level_changed.connect(_on_level)
	state.stage_changed.connect(func(_stage: Dictionary) -> void:
		view.restage()
		_draw_due = true)
	state.said.connect(func(text: String, bad: bool) -> void: shell.say(text, bad))
	state.fly_requested.connect(func(tile: Vector2i, level: int, uid: int) -> void:
		state.set_level(level)
		camera.look(Vector2(tile) + Vector2(0.5, 0.5), level)
		if uid != 0:
			state.set_selection(PackedInt64Array([uid])))

func enter() -> void:
	if active:
		return
	if not _opened:
		var started := Time.get_ticks_msec()
		if not _open():
			_world.messages.add_line("The map editor could not open the maps; see the output.")
			return
		var at: Vector2i = TileSpace.to_tile(_world.views[_world.conn.own_id()].position) if _world.views.has(_world.conn.own_id()) else Vector2i.ZERO
		state.level = _world.plane
		camera.look(Vector2(at) + Vector2(0.5, 0.5), state.level)
		print("[editor] opened in %d ms" % (Time.get_ticks_msec() - started))
	active = true
	_saved_since_entry = false
	_world.rig.locked = true
	_world.rig.keys_blocked = true
	_world.menu.close()
	_world.tooltip.visible = false
	_hidden.clear()
	for node: Node in _world.find_children("*", "CanvasLayer", true, false) + [_world.map, _world.ground, _world.cache, _world.guide,
			_world.trams, _world.destination_marker, _world.target_marker]:
		if not is_ancestor_of(node) and node != self and node.get("visible") == true:
			node.visible = false
			_hidden.append(node)
	hide_game()
	visible = true
	shell.visible = true
	camera.camera.current = true
	if _left_with_heights:
		view.restore_heights()
	_set_level_look()
	_grid_due = true
	_draw_due = true

func leave() -> void:
	if not active:
		return
	if _pressed:
		_release()
	active = false
	visible = false
	shell.visible = false
	for node: Node in _hidden:
		if is_instance_valid(node):
			node.visible = true
	_hidden.clear()
	view.keep_heights()
	_left_with_heights = true
	for id: int in _world.views:
		_world.views[id].visible = true
	_world.rig.locked = false
	_world.rig.keys_blocked = false
	_world.rig.camera.current = true
	_world._env.fog_enabled = true
	# The game's own ground, levels and light again.
	TileSpace.set_hills(_world._library.hills())
	_world._set_plane(_world.plane)
	if _saved_since_entry:
		_world.reload_maps()
		_saved_since_entry = false

## Keep what the server shows out of the picture; new things appear every tick.
func hide_game() -> void:
	for id: int in _world.views:
		_world.views[id].visible = false
	if _world.hover_frame.visible:
		_world.hover_frame.visible = false

## Call `then` once unsaved work is saved or given up.
func guard(then: Callable) -> void:
	if _opened:
		dialogs.guard(then)
	else:
		then.call()

# ---- the level, the look ----

func _set_level_look() -> void:
	var level := state.level
	TileSpace.floor_y = TileSpace.plane_y(level)
	TileSpace.below = level < 0
	camera.level = level
	camera.look(camera.focus_tile(), level)
	for drawn: Gizmos in [gizmos, _grid, _marks]:
		drawn.level = level
	_lines.level = level
	_lines.redraw()
	underlay.level = level
	underlay.show_data(underlay.data)
	var env: Environment = _world._env
	env.fog_enabled = false
	_world._sun.visible = level >= 0
	_world._horizon.visible = level >= 0
	_world._backdrop.visible = level >= 0
	env.background_mode = Environment.BG_COLOR if level < 0 else Environment.BG_SKY
	env.background_color = _world.Atmosphere.UNDERGROUND
	env.ambient_light_color = Color(0.72, 0.72, 0.74) if _work_light else (Color(0.62, 0.57, 0.5) if level < 0 else Color(0.34, 0.43, 0.72))
	env.ambient_light_energy = 1.3 if _work_light else (1.8 if level < 0 else 0.75)
	shell.show_level(level)

func set_work_light(on: bool) -> void:
	_work_light = on
	_set_level_look()

func set_lower_walls(on: bool) -> void:
	view.set_lower_walls(on)

func filled_check() -> CheckBox:
	var box := Kit.check("Filled (F)", "Rectangles are filled, not only their edge", filled, func(on: bool) -> void:
		_set_filled(on))
	_filled_checks.append(box)
	return box

func lower_walls_check() -> CheckBox:
	return Kit.check("Lower walls", "Cut the walls down to see into rooms", false, set_lower_walls)

func _set_filled(on: bool) -> void:
	filled = on
	for box: CheckBox in _filled_checks:
		box.set_pressed_no_signal(on)
	_draw_due = true

func _on_level(level: int) -> void:
	for tool: Object in tools.values():
		tool.cancel()
	_set_level_look()
	view.forget()
	_grid_due = true
	_draw_due = true

# ---- the document changing ----

func _on_document_changed(delta: Dictionary) -> void:
	var started := Time.get_ticks_usec()
	view.apply(delta)
	hovering = false
	_draw_due = true
	_problem_wait = PROBLEM_DELAY
	if _overlay != 0:
		_grid_due = true
	if OS.is_debug_build() and Time.get_ticks_usec() - started > 50000:
		print("[hitch] editor redraw: %d ms" % ((Time.get_ticks_usec() - started) / 1000))

func heights_changed() -> void:
	_grid_due = _grid_due or _overlay != 0
	_draw_due = true

func _weigh_square() -> void:
	var at := Grid.square_of(Vector2i(camera.focus_tile().floor()), state.level)
	shell.meter.show_square("%d_%d" % [at.x, at.y], view.objects_on(at))

func _refresh_document() -> void:
	_problems = doc.problems()
	var unsaved := _unsaved()
	var errors := _problems.filter(func(p: Dictionary) -> bool: return p.severity == "error").size()
	_side.set_tab_title(problems_panel.get_index(), "Problems (%d)" % _problems.size() if not _problems.is_empty() else "Problems")
	shell.show_document(unsaved, errors, _problems.size() - errors, doc.undo_label())
	_draw_marks()
	_weigh_square()

## Files that saving would write: one a square, and one for all the zones.
func _unsaved() -> int:
	return doc.dirty().size() + int(doc.zones_dirty())

# ---- tools, brush, selection ----

func tool() -> Object:
	return tools[state.tool]

func _show_tool() -> void:
	if not tool().has_meta("options"):
		tool().set_meta("options", tool().options())
	shell.show_tool(state.tool, tool().get_meta("options"))
	_draw_due = true

## A wall goes to the wall tool; anything else to be placed, to the place tool.
func _on_brush(brush: Dictionary) -> void:
	_draw_due = true
	# A row of houses faces one way: the turn stays from one pick to the next, until the hand is emptied or takes up
	# something that has a turn of its own.
	if brush.is_empty() or brush.type == "clip" or int(brush.get("rot", 0)) != 0:
		turns = 0
	if brush.is_empty():
		return
	tools.place.brush_changed(brush)
	if state.tool == "scatter" and brush.type == "entry" and brush.kind == "object" and not definition(brush.key).get("wall", false):
		return
	if brush.type == "clip":
		state.set_tool("place")
	elif definition(brush.key).get("wall", false):
		if state.tool != "wall":
			state.set_tool("wall")
	elif not (state.tool == "people" and brush.kind != "object"):
		state.set_tool("place")

var _definitions := {}

## The catalogue's entry for `key`, or an empty one.
func definition(key: String) -> Dictionary:
	if _definitions.is_empty():
		for entry: Dictionary in doc.catalogue():
			_definitions[entry.key] = entry
	return _definitions.get(key, {})

## Take `key` in hand, to place.
func take_up(key: String) -> void:
	state.set_brush({"type": "entry", "kind": key.get_slice(".", 0), "key": key, "rot": 0})
	state.say("%s is in hand: click to place it." % definition(key).get("name", key))

## The definitions were edited: read them again, with any map that changed with them and is not being edited here.
func definitions_changed() -> void:
	if not _opened:
		return
	var error: String = doc.reread_definitions()
	if not error.is_empty():
		state.say(error, true)
		return
	_definitions.clear()
	dialogs._catalogue = null
	palette.read_catalogue()
	palette.refresh(true)
	_inspector.read_catalogue()
	var unsaved: Array = doc.dirty()
	var theirs: Array[Vector3i] = []
	for square: Vector3i in doc.changed_on_disk():
		if square not in unsaved:
			theirs.append(square)
	if not theirs.is_empty():
		state.apply(doc.reload_from_disk(theirs))
	view.forget()
	_draw_due = true
	_problem_wait = PROBLEM_DELAY

func show_maps_on_leaving() -> void:
	_saved_since_entry = true

## The data editor over this one, at what is selected, in hand or under the pointer.
func edit_definition() -> void:
	var key := ""
	if not state.selection.is_empty():
		key = doc.entry(state.selection[0]).get("key", "")
	elif state.brush.get("type", "") == "entry":
		key = state.brush.key
	elif cursor_ok:
		var under := pick_at(_hover_screen)
		key = doc.entry(under).get("key", "") if under != 0 else ""
	_world.open_data_editor(key)

func used_brush(brush: Dictionary) -> void:
	var held := brush.duplicate(true)
	if _hotbar.any(func(b: Dictionary) -> bool: return b == held):
		return
	_hotbar.push_front(held)
	_hotbar.resize(mini(_hotbar.size(), Shell.HOTBAR))
	shell.show_hotbar(_hotbar.map(func(b: Dictionary) -> Array:
		if b.type == "clip":
			var name: String = b.clip.get("name", "")
			return [name if not name.is_empty() else "clip", "Stamp"]
		var called: String = definition(b.key).get("name", b.key)
		return [called, called]))

func use_slot(index: int) -> void:
	if index < _hotbar.size():
		state.set_brush(_hotbar[index].duplicate(true))

func erasing() -> bool:
	return _erase_held

## Where the pointer is on the screen.
func pointer() -> Vector2:
	return _hover_screen

## Everything under a point of the screen, nearest first: what its ray meets, then what it passes within a few pixels
## of (a pole far away is thinner than a hand is steady), then what else covers the tile.
func all_at(screen: Vector2) -> PackedInt64Array:
	var rays := []
	for off: Vector2 in [Vector2.ZERO, Vector2(NEAR_PX, 0), Vector2(-NEAR_PX, 0), Vector2(0, NEAR_PX), Vector2(0, -NEAR_PX)]:
		rays.append([camera.camera.project_ray_origin(screen + off), camera.camera.project_ray_normal(screen + off)])
	var found := view.under_rays(rays, state.level)
	if cursor_ok:
		for uid: int in doc.pick(cursor, state.level):
			if not found.has(uid):
				found.append(uid)
	return touchable(found)

## The nearest of them, or 0.
func pick_at(screen: Vector2) -> int:
	var found := all_at(screen)
	return found[0] if not found.is_empty() else 0

## The name an entry goes by.
func name_of(uid: int) -> String:
	var entry: Dictionary = doc.entry(uid)
	return definition(entry.key).get("name", entry.key) if not entry.is_empty() else ""

## A few words beside the pointer, until the next redraw.
func label_pointer(text: String) -> void:
	_tag.text = text
	_tag.reset_size()
	_tag.position = _hover_screen + Vector2(18, 14)
	_tag.visible = true

## A menu of `uids` at the pointer; the one gone over is outlined, the one clicked is selected.
func choose_among(uids: PackedInt64Array) -> void:
	choices.clear()
	for uid: int in uids:
		var entry: Dictionary = doc.entry(uid)
		choices.add_item("%s   (%d, %d)" % [name_of(uid), entry.tile.x, entry.tile.y])
		choices.set_item_metadata(choices.item_count - 1, uid)
	choices.reset_size()
	choices.position = Vector2i(get_viewport().get_screen_transform() * _hover_screen)
	choices.popup()

func outline_entry(g: Gizmos, uid: int, color: Color) -> void:
	var entry: Dictionary = doc.entry(uid)
	if entry.is_empty() or entry.level != state.level:
		return
	if definition(entry.key).get("wall", false):
		g.wall_edge(entry.tile, entry.rot, color)
		return
	g.region(doc.footprint(entry.key, entry.tile, entry.get("rot", 0)), color)
	var box := view.box_of(uid)
	if box.size != Vector3.ZERO:
		g.box(box.grow(0.03), Color(color, 0.7))

## So many are outlined together, by the ground they stand on: a box round each would be a tangle, and slow.
func _outline_many(uids: PackedInt64Array) -> void:
	var tiles := {}
	for uid: int in uids:
		var entry: Dictionary = view.entry_of(uid)
		if entry.is_empty():
			continue
		var def := definition(entry.key)
		if def.get("wall", false):
			gizmos.wall_edge(Vector2i(entry.x, entry.y), entry.rot, Gizmos.SELECTED)
		elif def.get("width", 1) == 1 and def.get("length", 1) == 1 and def.get("size", 1) == 1:
			tiles[Vector2i(entry.x, entry.y)] = true
		else:
			for tile: Vector2i in doc.footprint(entry.key, Vector2i(entry.x, entry.y), entry.get("rot", 0)):
				tiles[tile] = true
	gizmos.region(tiles.keys(), Gizmos.SELECTED)

func turn(by: int) -> void:
	_draw_due = true
	if state.brush.is_empty() and not state.selection.is_empty():
		var tiles := []
		for uid: int in state.selection:
			var entry: Dictionary = doc.entry(uid)
			tiles.append_array(doc.footprint(entry.key, entry.tile, entry.get("rot", 0)))
		var pivot2: Vector2i
		if state.selection.size() == 1:
			pivot2 = doc.entry(state.selection[0]).tile * 2 + Vector2i.ONE
		else:
			var rect := Grid.bounds(tiles)
			pivot2 = rect.position * 2 + rect.size
		state.apply(doc.rotate(state.selection, by, pivot2))
	else:
		turns = posmod(turns + by, 4)

func delete_selection() -> void:
	if not state.selection.is_empty():
		state.apply(doc.erase(state.selection))

func copy() -> bool:
	if state.selection.is_empty():
		state.say("Select something to copy first", true)
		return false
	var clip := state.selection_clip("")
	if clip.is_empty():
		return false
	_clipboard = clip
	state.say("Copied %d" % state.selection.size())
	return true

func paste() -> void:
	if _clipboard.is_empty():
		state.say("Nothing copied yet", true)
		return
	state.set_brush({"type": "clip", "clip": _clipboard})

func cut() -> void:
	if copy():
		delete_selection()

func duplicate_selection() -> void:
	if copy():
		paste()

func reflect() -> void:
	if mirror_axes == 0:
		state.say("Turn the mirror on (M) to say where the axis is", true)
	elif state.selection.is_empty():
		state.say("Select what to reflect first", true)
	else:
		state.apply(doc.reflect(state.selection))

func move_selection(by: Vector2i, nudge: bool) -> void:
	if state.selection.is_empty():
		return
	if not nudge:
		state.apply(doc.move_by(state.selection, by, 0))
		return
	state.edit("Nudge", func() -> Dictionary:
		var last := {"ok": true, "error": "", "squares": []}
		var squares := []
		for uid: int in state.selection:
			var entry: Dictionary = doc.entry(uid)
			if entry.get("kind", "") != "object":
				continue
			var limit: int = doc.loose_limits(entry.key).nudge
			var to: Vector2i = (entry.nudge + by * 5).clamp(-Vector2i.ONE * limit, Vector2i.ONE * limit)
			if to != entry.nudge:
				last = doc.set_fields(uid, {"nudge": to})
				squares.append_array(last.squares)
		if last.ok:
			last.squares = squares
		return last)

func new_square() -> void:
	var at := Grid.square_of(cursor if cursor_ok else Vector2i(camera.focus_tile().floor()), state.level)
	state.apply(doc.create_square(Vector2i(at.x, at.y), at.z))

func eyedropper() -> void:
	var uid := pick_at(_hover_screen)
	if uid != 0:
		var entry: Dictionary = doc.entry(uid)
		var brush := {"type": "entry", "kind": entry.kind, "key": entry.key, "rot": entry.get("rot", 0)}
		for field: String in ["nudge", "yaw", "scale", "wander"]:
			if entry.has(field):
				brush[field] = entry[field]
		state.set_brush(brush)
		state.say("Picked up %s" % definition(entry.key).get("name", entry.key))
	elif cursor_ok:
		var surface: String = doc.ground_at(cursor, state.level)
		if surface != ".":
			state.clear_brush()
			state.set_tool("ground")
			tools.ground.set_surface(surface)
			state.say("Picked up that ground")

func escape() -> void:
	_draw_due = true
	if _picking_axis:
		_picking_axis = false
		return
	_pressed = false
	if tool().cancel():
		return
	if not state.brush.is_empty():
		state.clear_brush()
	elif not state.selection.is_empty():
		state.set_selection(PackedInt64Array())
	else:
		var unsaved := _unsaved()
		var note := " The %d unsaved files are kept until you quit." % unsaved if unsaved > 0 else ""
		shell.confirm("Leave the map editor?" + note, "Leave", leave)

# ---- the mirror ----

func _square_key() -> String:
	var at := camera.focus_tile()
	return "%d_%d" % [floori(at.x / 64.0), floori(at.y / 64.0)]

func toggle_mirror() -> void:
	if mirror_axes != 0:
		mirror_axes = 0
		_picking_axis = false
		_keep_square_settings()
	else:
		var kept: Dictionary = _settings.squares.get(_square_key(), {})
		_axes_choice = kept.get("axes", _axes_choice)
		mirror_axes = _axes_choice
		if kept.has("axis2"):
			axis2 = Vector2i(int(kept.axis2[0]), int(kept.axis2[1]))
			state.say("Mirror on. Shift+M moves the axis.")
		else:
			pick_axis()
	_mirror_changed()

func pick_axis() -> void:
	if mirror_axes == 0:
		mirror_axes = _axes_choice
	_picking_axis = true
	state.say("Click where the mirror axis lies (a tile line or a tile's middle)")
	_mirror_changed()

func set_axes(axes: int) -> void:
	_axes_choice = axes
	if mirror_axes != 0:
		mirror_axes = axes
		_keep_square_settings()
	_mirror_changed()

func set_axis(at2: Vector2i) -> void:
	axis2 = at2
	_picking_axis = false
	state.say("Mirror axis set. Shift+M moves it.")
	_keep_square_settings()
	_mirror_changed()

func _mirror_changed() -> void:
	shell.show_mirror(mirror_axes != 0, mirror_axes if mirror_axes != 0 else _axes_choice)
	_sync_mirror(false)
	_draw_due = true
	_draw_marks()

## `Alt` held edits one side only.
func _sync_mirror(one_side: bool) -> void:
	var wanted := [0 if one_side or _picking_axis else mirror_axes, axis2]
	if wanted != _sent_mirror:
		_sent_mirror = wanted
		doc.set_mirror(wanted[0], wanted[1])
		_draw_due = true

# ---- what is kept beside the map ----

func _argument(prefix: String) -> String:
	for argument in OS.get_cmdline_user_args():
		if argument.begins_with(prefix):
			return argument.substr(prefix.length())
	return ""

func _settings_path() -> String:
	var given := _argument("--editor-settings=")
	return given if not given.is_empty() else ProjectSettings.globalize_path(SETTINGS)

func _load_settings() -> void:
	var path := _settings_path()
	if FileAccess.file_exists(path):
		var read: Variant = JSON.parse_string(FileAccess.get_file_as_string(path))
		if read is Dictionary and read.get("squares") is Dictionary:
			_settings = read
		else:
			push_warning("editor: %s is not what was expected; ignored" % path)

func _keep_square_settings() -> void:
	var key := _square_key()
	var kept: Dictionary = _settings.squares.get(key, {})
	if mirror_axes != 0 and not _picking_axis:
		kept.axes = mirror_axes
		kept.axis2 = [axis2.x, axis2.y]
	if underlay.data.is_empty():
		kept.erase("reference")
	else:
		kept.reference = underlay.data
	_settings.squares[key] = kept
	var file := FileAccess.open(_settings_path(), FileAccess.WRITE)
	if file == null:
		push_warning("editor: cannot write %s" % _settings_path())
		return
	file.store_string(JSON.stringify(_settings, "\t") + "\n")

var _shown_square := ""

## The reference image belongs to a square: show that of the one looked at.
func _follow_square() -> void:
	var key := _square_key()
	if key == _shown_square:
		return
	_shown_square = key
	_weigh_square()
	var kept: Dictionary = _settings.squares.get(key, {})
	if kept.has("reference"):
		underlay.show_data(kept.reference)

# ---- saving, playing ----

func save() -> void:
	_play_to = []
	dialogs.save()

## Save, reload, leave and stand on the tile under the cursor.
func play() -> void:
	problems_panel.refresh()
	var error: Dictionary = problems_panel.first_error()
	if not error.is_empty():
		state.say("Fix this before playing: %s" % error.message, true)
		problems_panel.jump(error)
		return
	_play_to = [cursor if cursor_ok else Vector2i(camera.focus_tile().floor()), state.level]
	dialogs.save()

## The files are written: have the server reread them, then go and play if that was asked for.
func _on_saved(written: PackedStringArray) -> void:
	_draw_due = true
	_problem_wait = PROBLEM_DELAY
	state.say("Saved %d files. Reloading..." % written.size())
	reload_server(func(ok: bool, message: String) -> void:
		state.say(message, not ok)
		_after_reload(ok))

func _after_reload(ok: bool) -> void:
	var to := _play_to
	_play_to = []
	if ok and not to.is_empty():
		leave()
		_world.say_to_server("::tele %d %d %d" % [to[0].x, to[0].y, to[1]])

## Ask the server to reread the maps; `then.call(ok, message)` when it answers or gives up.
func reload_server(then: Callable) -> void:
	_saved_since_entry = true
	if not _world.say_to_server("::reload maps"):
		then.call(false, "Saved, but the server is not there to reload")
		return
	_pending_reload = then
	_reload_left = RELOAD_TIMEOUT

func on_server_message(text: String) -> void:
	if not _pending_reload.is_valid():
		return
	if text.begins_with("Maps reloaded") or text.begins_with("Maps not reloaded"):
		var then := _pending_reload
		_pending_reload = Callable()
		then.call(text.begins_with("Maps reloaded"), text)

# ---- every frame ----

func _text_focused() -> bool:
	var focused := get_viewport().gui_get_focus_owner()
	return focused is LineEdit or focused is TextEdit or Modal.is_open()

func _process(delta: float) -> void:
	if _pending_reload.is_valid():
		_reload_left -= delta
		if _reload_left <= 0.0:
			var then := _pending_reload
			_pending_reload = Callable()
			then.call(false, "Saved, but the server did not answer the reload")
	if not active:
		return
	var typing := _text_focused()
	camera.keys_blocked = typing
	view.show_around(Vector2i(camera.focus_tile().floor()), state.level)
	view.set_wall_lines(camera.top or _overlay == 1, state.level)
	var erase := not typing and Input.is_key_pressed(KEY_X) and not Input.is_key_pressed(KEY_CTRL)
	if erase != _erase_held:
		_erase_held = erase
		_draw_due = true
	_sync_mirror(Input.is_key_pressed(KEY_ALT))
	_follow_square()
	if _pressed:
		tool().hold(delta)
	if _problem_wait > 0.0:
		_problem_wait -= delta
		if _problem_wait <= 0.0:
			_refresh_document()
	if camera.focus_tile().distance_to(Vector2(_grid_at)) > 8.0:
		_grid_due = true
	if _grid_due:
		_grid_due = false
		_draw_grid()
		_draw_marks()
	if _draw_due:
		_draw_due = false
		_redraw()

func _redraw() -> void:
	gizmos.clear()
	_tag.visible = false
	var ghosts: Array = []
	if _picking_axis:
		if cursor_ok:
			_mirror_lines(gizmos, Vector2i((point * 2.0).round()), _axes_choice)
	else:
		if state.selection.size() > MANY:
			_outline_many(state.selection)
		else:
			for uid: int in state.selection:
				outline_entry(gizmos, uid, Gizmos.SELECTED)
		for uid: int in (doc.twins(state.selection).slice(0, 300) if mirror_axes != 0 else PackedInt64Array()):
			outline_entry(gizmos, uid, Gizmos.TWIN)
		tool().draw(gizmos, ghosts)
	gizmos.ghosts(ghosts)
	gizmos.commit()
	shell.show_hint("Click: put the mirror axis here." if _picking_axis else tool().hint())
	var square := Grid.square_of(cursor, state.level)
	shell.show_cursor("tile %d, %d   level %d   square %d_%d" % [cursor.x, cursor.y, state.level, square.x, square.y] if cursor_ok else "")

func _mirror_lines(g: Gizmos, at2: Vector2i, axes: int) -> void:
	var around := camera.focus_tile().round()
	if axes & 1 != 0:
		var x := at2.x / 2.0
		g.ground_line(Vector2(x, around.y - GRID_REACH), Vector2(x, around.y + GRID_REACH), Gizmos.MIRROR, 0.12)
	if axes & 2 != 0:
		var y := at2.y / 2.0
		g.ground_line(Vector2(around.x - GRID_REACH, y), Vector2(around.x + GRID_REACH, y), Gizmos.MIRROR, 0.12)

func _draw_grid() -> void:
	_grid_at = Vector2i(camera.focus_tile().round())
	_grid.clear()
	_lines.show_around(_grid_at, GRID_REACH)
	if _overlay != 0:
		_draw_overlay(Rect2i(_grid_at - Vector2i.ONE * GRID_REACH, Vector2i.ONE * GRID_REACH * 2))
	_grid.commit()

func _grid_color(line: int) -> Color:
	if posmod(line, 64) == 0:
		return Color(Gizmos.SELECTED, 0.7)
	return Color(1, 1, 1, 0.2 if posmod(line, 8) == 0 else 0.08)

func cycle_overlay() -> void:
	_overlay = (_overlay + 1) % 3
	state.say(["Overlays off", "Overlay: blocked tiles and walls", "Overlay: heights and cliffs"][_overlay])
	_grid_due = true

func _draw_overlay(area: Rect2i) -> void:
	if _overlay == 1:
		for uid: int in doc.in_rect(area, state.level, PackedStringArray(["object"])):
			var entry: Dictionary = doc.entry(uid)
			var def := definition(entry.key)
			if def.get("wall", false):
				_grid.wall_edge(entry.tile, entry.rot, Gizmos.WALL, 0.35)
			elif def.get("blocks_walk", false):
				for tile: Vector2i in doc.footprint(entry.key, entry.tile, entry.rot):
					_grid.fill_tile(tile, Color(Gizmos.BAD, 0.3), 0.04)
	elif state.level == 0:
		for y in range(area.position.y, area.end.y):
			for x in range(area.position.x, area.end.x):
				var corner := Vector2i(x, y)
				var height: int = doc.corner_height(corner)
				if height != 0:
					_grid.fill_tile(corner, Color(Gizmos.MIRROR if height > 0 else Gizmos.ZONE, clampf(absf(height) / 16.0, 0.05, 0.45)), 0.03)
				for step: Vector2i in [Vector2i(1, 0), Vector2i(0, 1)]:
					if absi(doc.corner_height(corner + step) - height) > 4:
						_grid.ground_line(Vector2(corner), Vector2(corner + step), Gizmos.BAD, 0.06)

## The mirror axis and the places that have something wrong with them.
func _draw_marks() -> void:
	_marks.clear()
	if mirror_axes != 0 and not _picking_axis:
		_mirror_lines(_marks, axis2, mirror_axes)
	for problem: Dictionary in _problems.slice(0, 100):
		if problem.square.z != state.level:
			continue
		var color := Gizmos.BAD if problem.severity == "error" else Gizmos.WALL
		var at := Vector2(problem.tile) + Vector2(0.5, 0.5)
		_marks.pin(at, color, 0.3, 1.6)
		_marks.label(_marks.at(at, 2.6), "!", color)
	_marks.commit()

# ---- input ----

## Where the pointer is on the ground.
func point_at(screen: Vector2) -> void:
	if screen != _hover_screen:
		hovering = true
	if screen != _hover_screen and state.tool == "select":
		_draw_due = true  # what a click would choose changes within a tile
	_hover_screen = screen
	var hit: Variant = camera.ground_hit(screen)
	var was := [cursor, point, cursor_ok]
	cursor_ok = hit != null
	if cursor_ok:
		point = Vector2(hit.x, -hit.z)
		cursor = Vector2i(point.floor())
	# Redrawing for every pixel is wasted: a tenth of a tile is finer than anything snaps to.
	if was[0] != cursor or was[2] != cursor_ok or (point * 10.0).round() != (was[1] * 10.0).round():
		_draw_due = true

func _press(event: InputEventMouseButton) -> void:
	get_viewport().gui_release_focus()
	point_at(event.position)
	if _picking_axis:
		if cursor_ok:
			set_axis(Vector2i((point * 2.0).round()))
		return
	if underlay.movable():
		_pressed = true
		return
	if not cursor_ok:
		return
	_pressed = true
	_sync_mirror(event.alt_pressed)
	tool().press(event)
	_draw_due = true

func _release() -> void:
	if not _pressed:
		return
	_pressed = false
	if not underlay.movable():
		tool().release()
	_draw_due = true

func _unhandled_input(event: InputEvent) -> void:
	if not active or Modal.is_open():
		return
	if event is InputEventMouseButton:
		_mouse_button(event)
	elif event is InputEventMouseMotion:
		_mouse_motion(event)
	elif event is InputEventKey:
		if event.pressed:
			key_pressed(event)
		_draw_due = true
	get_viewport().set_input_as_handled()

func _mouse_button(event: InputEventMouseButton) -> void:
	match event.button_index:
		MOUSE_BUTTON_LEFT:
			if event.pressed:
				_press(event)
			else:
				point_at(event.position)
				_release()
		MOUSE_BUTTON_WHEEL_UP, MOUSE_BUTTON_WHEEL_DOWN:
			if event.pressed:
				var closer := event.button_index == MOUSE_BUTTON_WHEEL_UP
				camera.zoom(0.87 if closer else 1.15, camera.ground_hit(event.position))

func _mouse_motion(event: InputEventMouseMotion) -> void:
	if event.button_mask & MOUSE_BUTTON_MASK_RIGHT != 0:
		camera.orbit(event.relative)
	elif event.button_mask & MOUSE_BUTTON_MASK_MIDDLE != 0:
		camera.drag(event.relative)
	var before := point
	point_at(event.position)
	if not _pressed:
		return
	# A release the game never saw (focus lost, say) must not leave the tool dragging.
	if event.button_mask & MOUSE_BUTTON_MASK_LEFT == 0:
		_release()
	elif underlay.movable():
		underlay.move(point - before)
	else:
		tool().motion()

const ARROWS := {KEY_LEFT: Vector2i(-1, 0), KEY_RIGHT: Vector2i(1, 0), KEY_UP: Vector2i(0, 1), KEY_DOWN: Vector2i(0, -1)}

## Arrows as seen: up is away from the camera.
func _arrow(key: Key) -> Vector2i:
	var quarter := roundi(camera.yaw / (PI / 2.0))
	return Grid.turned(ARROWS[key], quarter)

func key_pressed(event: InputEventKey) -> void:
	var code := event.keycode
	var repeats := ARROWS.has(code) or code in [KEY_BRACKETLEFT, KEY_BRACKETRIGHT]
	if event.echo and not repeats and not (code == KEY_Z or code == KEY_Y):
		return
	if event.ctrl_pressed or event.meta_pressed:
		match code:
			KEY_Z:
				if event.shift_pressed:
					state.redo()
				else:
					state.undo()
			KEY_Y: state.redo()
			KEY_S: save()
			KEY_C: copy()
			KEY_X: cut()
			KEY_V: paste()
			KEY_D: duplicate_selection()
			KEY_G: state.stamp_requested.emit()
			KEY_N: new_square()
			KEY_P: open_commands()
			_:
				if ARROWS.has(code):
					move_selection(_arrow(code), true)
		return
	if code >= KEY_1 and code <= KEY_9 and event.shift_pressed:
		use_slot(code - KEY_1)
		return
	if code >= KEY_1 and code < KEY_1 + Shell.TOOLS.size():
		state.set_tool(Shell.TOOLS[code - KEY_1][0])
		return
	if tool().key(event):
		return
	match code:
		KEY_F4: leave()
		KEY_F5: play()
		KEY_F8: next_problem()
		KEY_F6: edit_definition()
		KEY_F11: shell.toggle_panels()
		KEY_SLASH, KEY_KP_DIVIDE:
			palette.focus_search()
		KEY_R: turn(-1 if event.shift_pressed else 1)
		KEY_DELETE, KEY_BACKSPACE: delete_selection()
		KEY_BRACKETLEFT: _resize(-1)
		KEY_BRACKETRIGHT: _resize(1)
		KEY_F:
			if event.shift_pressed:
				reflect()
			else:
				_set_filled(not filled)
				state.say("Filled" if filled else "Outline")
		KEY_M:
			if event.shift_pressed:
				pick_axis()
			else:
				toggle_mirror()
		KEY_I: eyedropper()
		KEY_O: cycle_overlay()
		KEY_T: camera.toggle_top()
		KEY_Q: camera.turn(1)
		KEY_E: camera.turn(-1)
		KEY_HOME: frame_selection()
		KEY_PAGEUP: state.set_level(state.level + 1)
		KEY_PAGEDOWN: state.set_level(state.level - 1)
		KEY_ESCAPE: escape()
		_:
			if ARROWS.has(code):
				move_selection(_arrow(code), false)

func _resize(by: int) -> void:
	if state.tool == "place":
		tools.place.set_spacing(tools.place.spacing + by)
		state.say("Spacing %d" % tools.place.spacing)
	else:
		size = clampi(size + by, 1, 16)
		state.say("Size %d" % size)
	_draw_due = true

func frame_selection() -> void:
	var tiles := []
	for uid: int in state.selection:
		var entry: Dictionary = doc.entry(uid)
		tiles.append_array(doc.footprint(entry.key, entry.tile, entry.get("rot", 0)))
	if not tiles.is_empty():
		camera.frame(Grid.bounds(tiles))
