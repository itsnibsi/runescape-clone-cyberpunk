extends Node
## Headless check of the map editor, run with `-- --quit-after-editor-smoke --server=<path>`, plus
## `--editor-settings=`, `--editor-lists=` and `--editor-stamps=` so it leaves the author's alone, and `--content=` a
## copy of the content to check saving and playing. Drives the editor by clicks and keys where it can. Prints `EDITOR_OK` or
## `EDITOR_FAIL:<reason>`. `--editor-only=interface` checks only the interface editor. With a window, `--editor-shots=<folder>` also writes screenshots on the way.

const Grid := preload("res://scripts/editor/grid_math.gd")
const TileSpace := preload("res://scripts/tile_space.gd")
const StageList := preload("res://scripts/editor/panels/stage_list.gd")
const Dialogs := preload("res://scripts/editor/panels/dialogs.gd")
const Models := preload("res://scripts/models.gd")
const Stamps := preload("res://scripts/editor/panels/stamps_panel.gd")
const DataSmoke := preload("res://scripts/editor/data/data_smoke.gd")
const UiSmoke := preload("res://scripts/editor/ui/ui_smoke.gd")
const TIMEOUT_MS := 20000

var _world: Node3D
var _editor: Node3D
var _doc: Object
var _shots := ""
var _failed := false
var _slowest := 0.0
var _slowest_here := 0.0
var _slow_frame := 0.0
var _slow_what := ""

func run(args: PackedStringArray) -> void:
	get_tree().root.size = Vector2i(1600, 900)
	for argument in args:
		if argument.begins_with("--editor-size="):  # 1280x720
			var size := argument.substr("--editor-size=".length()).split("x")
			get_tree().root.size = Vector2i(int(size[0]), int(size[1]))
		if argument.begins_with("--editor-shots="):
			_shots = argument.substr("--editor-shots=".length())
		if argument.begins_with("--editor-stamps="):
			_copy_starters(argument.substr("--editor-stamps=".length()))
	_world = load("res://scripts/world_view.gd").new()
	_world.db_path = ":memory:"
	_world.player_name = "Editor Smoke"
	add_child(_world)
	var conn: Node = _world.conn
	if not await _until(func() -> bool: return conn.own_id() >= 0 and _world.views.has(conn.own_id())):
		return _fail("no own entity view (%s)" % conn.last_error())
	_world.chat.submit_text("::tele 32 23")
	var settled := func() -> bool: return (not _world.riding and not _world.rig.locked and not _world.cinema.active
			and _tile() == Vector2i(32, 23))
	if not await _until(settled):
		return _fail("never got to the spawn")
	await _frames(20)

	if "--editor-only=interface" in args:
		var wrong: String = await UiSmoke.new(self, _world).run()
		if wrong.is_empty():
			print("EDITOR_OK")
		else:
			_fail("interface editor: " + wrong)
		conn.shutdown()
		get_tree().quit(0 if wrong.is_empty() else 1)
		return

	await _shot("0_game_before")
	_key(KEY_F4)
	await _frames(2)
	if not _world.editing_map():
		return _fail("F4 did not open the editor")
	_editor = _world.editor
	_doc = _editor.doc
	var state: RefCounted = _editor.state
	if _world.map.visible or not _editor.shell.visible:
		return _fail("the game's view was not put away")
	# A run that failed on this copy of the content left its unsaved work to be offered.
	await _frames(2)
	if _on_a_copy() and is_instance_valid(_editor.dialogs.modal):
		for button: Button in _editor.dialogs.modal.buttons.get_children():
			if button.text == "Throw it away":
				button.pressed.emit()
				break
		await _frames(2)
	if not _doc.dirty().is_empty():
		return _fail("a document just opened is dirty: %s" % [_doc.dirty()])
	if not await _until(func() -> bool: return _editor.view.settled()):
		return _fail("the editor's view never settled")

	_progress("finding clear ground")
	var clear := _find_clear(14, 10)
	if clear.size == Vector2i.ZERO:
		return _fail("no clear ground near the spawn to build on")
	var at := clear.position
	_editor.camera.frame(clear.grow(3))
	if not _editor.camera.top:
		_key(KEY_T)
	await _frames(5)
	if not await _thumbnails():
		return
	await _shot("1_opened")
	# Every click below goes through the pointer's ray, so check that it lands where it says.
	_move_to(at)
	await _frames(1)
	if _editor.cursor != at:
		return _fail("the pointer over %s reads %s" % [at, _editor.cursor])

	await _budget(at)
	_progress("Place, by the palette's brush and a click.")
	# Place, by the palette's brush and a click.
	var crate := _catalogued("object", func(e: Dictionary) -> bool: return not e.wall and e.blocks_walk and e.width == 1 and e.length == 1)
	var wall := _catalogued("object", func(e: Dictionary) -> bool: return e.wall)
	var person := _catalogued("npc", func(_e: Dictionary) -> bool: return true)
	if crate.is_empty() or wall.is_empty() or person.is_empty():
		return _fail("the catalogue lacks a crate, a wall or a person")
	_editor.palette.search.text = _editor.definition(crate).name
	_editor.palette.refresh()
	_editor.palette.pick_first()
	if state.brush.get("type", "") != "entry" or state.tool != "place":
		return _fail("picking in the palette did not bring up the place tool (%s)" % [state.brush])
	state.set_brush({"type": "entry", "kind": "object", "key": crate, "rot": 0})
	_move_to(at + Vector2i(2, 2))
	await _frames(2)
	if _editor.gizmos.ghost_count() == 0:
		return _fail("no ghost under the pointer")
	await _shot("2_ghost")
	_click(at + Vector2i(2, 2))
	await _frames(2)
	var placed := _on(at + Vector2i(2, 2))
	if placed == 0:
		return _fail("a click did not place (%s)" % _editor.shell.message())
	_key(KEY_Z, true)
	if _on(at + Vector2i(2, 2)) != 0 or not _doc.dirty().is_empty():
		return _fail("undo did not take the crate back, or left the square dirty")
	_key(KEY_Y, true)
	placed = _on(at + Vector2i(2, 2))
	if placed == 0:
		return _fail("redo did not bring it back")

	_progress("A line, by Shift and drag.")
	# A line, by Shift and drag.
	_drag(at + Vector2i(1, 7), at + Vector2i(6, 7), true)
	await _frames(2)
	var line: PackedInt64Array = _doc.in_rect(Rect2i(at + Vector2i(1, 7), Vector2i(6, 1)), 0, PackedStringArray())
	if line.size() != 6:
		return _fail("a Shift drag placed %d of 6 (%s)" % [line.size(), _editor.shell.message()])

	_progress("Box select, move by arrows, turn, delete.")
	# Box select, move by arrows, turn, delete.
	_key(KEY_ESCAPE)
	_key(KEY_1)
	if state.tool != "select" or not state.brush.is_empty():
		return _fail("Esc and 1 did not give the select tool with nothing held")
	_drag(at + Vector2i(0, 7), at + Vector2i(7, 7))
	if state.selection.size() != 6:
		return _fail("box select took %d of 6" % state.selection.size())
	_key(KEY_UP)
	if _doc.in_rect(Rect2i(at + Vector2i(1, 8), Vector2i(6, 1)), 0, PackedStringArray()).size() != 6 or _on(at + Vector2i(1, 7)) != 0:
		return _fail("the arrow did not move the selection (%s)" % _editor.shell.message())
	_drag(at + Vector2i(1, 8), at + Vector2i(1, 7))
	if _doc.in_rect(Rect2i(at + Vector2i(1, 7), Vector2i(6, 1)), 0, PackedStringArray()).size() != 6:
		return _fail("dragging the selection did not move it back")
	_key(KEY_C, true)
	_key(KEY_V, true)
	if state.brush.get("type", "") != "clip" or state.tool != "place":
		return _fail("copy and paste did not hold a clip (%s)" % _editor.shell.message())
	_click(at + Vector2i(4, 9))
	if _doc.in_rect(Rect2i(at + Vector2i(1, 9), Vector2i(6, 1)), 0, PackedStringArray()).size() != 6:
		return _fail("the pasted clip did not land (%s)" % _editor.shell.message())
	_key(KEY_Z, true)
	_key(KEY_ESCAPE)
	_key(KEY_1)

	if not await _picks():
		return
	_editor.camera.frame(clear.grow(3))
	await _frames(3)
	if not await _until(func() -> bool: return _editor.view.settled()):
		return _fail("the view never settled again")

	_progress("A room of walls, mirrored.")
	# A room of walls, mirrored.
	_key(KEY_3)
	state.set_brush({"type": "entry", "kind": "object", "key": wall, "rot": 0})
	_editor.toggle_mirror()
	_editor.set_axis(Vector2i((at.x + 7) * 2, at.y * 2))
	_drag_corners(at + Vector2i(1, 1), at + Vector2i(5, 5))
	await _frames(2)
	var area := Rect2i(at + Vector2i(1, 1), Vector2i(4, 4))
	var twin_area := Rect2i(at + Vector2i(9, 1), Vector2i(4, 4))
	var walls := _walls(area)
	if walls != 16 or _walls(twin_area) != 16:
		return _fail("a mirrored 4 x 4 room has %d and %d walls, not 16 and 16 (%s)" % [walls, _walls(twin_area), _editor.shell.message()])
	if not await _wall_strips(area):
		return
	_move_to(at + Vector2i(6, 6))
	await _frames(2)
	await _shot("3_mirrored_room")
	_key(KEY_M)
	if _editor.mirror_axes != 0:
		return _fail("M did not turn the mirror off")

	_progress("Ground and heights.")
	# Ground and heights.
	_key(KEY_4)
	var before: String = _doc.ground_at(at + Vector2i(2, 3), 0)
	_editor.tools.ground.set_surface("c" if before != "c" else "g")
	_drag(at + Vector2i(1, 1), at + Vector2i(4, 4), true)
	await _frames(2)
	if _doc.ground_at(at + Vector2i(2, 3), 0) == before:
		return _fail("the ground did not change")
	_drag(at + Vector2i(1, 6), at + Vector2i(6, 6))
	_key(KEY_5)
	var corner := at + Vector2i(7, 8)
	var height: int = _doc.corner_height(corner)
	_click_point(Vector2(corner))
	await _frames(10)
	if _doc.corner_height(corner) <= height:
		return _fail("the height tool raised nothing (%s)" % _editor.shell.message())
	if not TileSpace.hilly:
		return _fail("the view did not take the new heights")
	await _shot("4_ground_and_hill")

	_progress("A person with a route, a zone, a condition.")
	# A person with a route, a zone, a condition.
	_key(KEY_6)
	state.set_brush({"type": "entry", "kind": "npc", "key": person, "rot": 0})
	_click(at + Vector2i(11, 7))
	await _frames(2)
	var npc := _on(at + Vector2i(11, 7))
	if npc == 0 or not _editor.view.has_node_for(npc):
		return _fail("no person was put down and drawn (%s)" % _editor.shell.message())
	_key(KEY_ESCAPE)
	_click(at + Vector2i(11, 7))
	if state.selection != PackedInt64Array([npc]):
		return _fail("could not click the person")
	_key(KEY_P)
	_click(at + Vector2i(12, 7))
	_click(at + Vector2i(12, 9))
	_key(KEY_ENTER)
	if _doc.entry(npc).route.size() != 2:
		return _fail("the route has %d stops" % _doc.entry(npc).route.size())
	await _shot("5_route")
	_key(KEY_7)
	var zones_before: int = _doc.zones().size()
	_drag(at + Vector2i(8, 6), at + Vector2i(12, 9))
	if _doc.zones().size() != zones_before + 1:
		return _fail("no zone was drawn")

	_progress("The stage list ghosts what is not there yet, and gives what is placed its From.")
	# The stage list ghosts what is not there yet, and gives what is placed its From.
	var stage: StageList = _editor.shell.stage_slot.get_child(0)
	var stage_var: String = _doc.vars()[0]
	_key(KEY_1)
	stage.choose(stage_var, 2)
	state.set_brush({"type": "entry", "kind": "object", "key": crate, "rot": 0})
	_click(at + Vector2i(13, 2))
	await _frames(2)
	var later := _on(at + Vector2i(13, 2))
	if later == 0:
		return _fail("nothing was placed at a stage (%s)" % _editor.shell.message())
	if _doc.entry(later).get("from", -1) != 2 or _doc.entry(later).get("var", "") != stage_var:
		return _fail("placing at a stage did not give a From: %s" % [_doc.entry(later)])
	if not _editor.view.has_node_for(later):
		return _fail("a conditioned crate has no node of its own")
	_key(KEY_ESCAPE)
	stage.choose(stage_var, 0)
	await _frames(2)
	if state.shown_at_stage(_doc.entry(later)):
		return _fail("the crate of a later stage is not ghosted")
	await _shot("6_stage")
	stage.choose("", null)

	_progress("A stamp, the reference image and saving.")
	var stamps: Stamps = _editor.shell.left.find_children("Stamps", "", true, false)[0]
	if stamps.stamps.is_empty():
		return _fail("there are no starter stamps")
	var before_stamp: int = _doc.in_rect(clear.grow(8), 0, PackedStringArray()).size()
	stamps.choose(stamps.stamps[0].name)
	if state.brush.get("type", "") != "clip" or state.tool != "place":
		return _fail("choosing a stamp did not hold it")
	_click(at + Vector2i(4, 4))
	if _doc.in_rect(clear.grow(8), 0, PackedStringArray()).size() <= before_stamp:
		return _fail("the starter stamp did not land (%s)" % _editor.shell.message())
	_key(KEY_Z, true)
	_key(KEY_ESCAPE)
	if not await _own_stamp(stamps, clear, crate, wall, person):
		return
	var picture := OS.get_user_data_dir().path_join("editor_smoke_reference.png")
	var image := Image.create(64, 64, false, Image.FORMAT_RGBA8)
	image.fill(Color(0.2, 0.6, 1.0))
	image.save_png(picture)
	_editor.underlay.use(picture)
	await _frames(2)
	if _editor.underlay.data.is_empty() or not _editor.underlay.movable():
		return _fail("the reference image did not load")
	var was_at: float = _editor.underlay.data.x
	_drag(at, at + Vector2i(3, 0))
	if not is_equal_approx(_editor.underlay.data.x, was_at + 3.0):
		return _fail("dragging did not move the reference image (%s)" % [_editor.underlay.data.x])
	await _shot("6b_reference")
	_editor.underlay.show_data({})
	_editor.underlay.changed.emit()
	DirAccess.remove_absolute(picture)
	# The smallest window the editor is made for.
	get_tree().root.size = Vector2i(1024, 640)
	await _frames(5)
	await _shot("6c_small")
	get_tree().root.size = Vector2i(1600, 900)
	await _frames(3)

	if not await _quick_ways(at, crate):
		return

	_progress("Measure and the other keys that only draw.")
	# Measure and the other keys that only draw.
	_key(KEY_8)
	_drag_corners(at, at + Vector2i(4, 3))
	if not _editor.tools.measure.text().begins_with("5.0 m"):
		return _fail("measured %s across a 4 x 3 diagonal" % _editor.tools.measure.text())
	for pressed: Key in [KEY_O, KEY_O, KEY_O, KEY_Q, KEY_E, KEY_HOME]:
		_key(pressed)
		await _frames(2)

	_progress("Levels.")
	# Levels.
	_key(KEY_PAGEUP)
	await _frames(3)
	if state.level != 1:
		return _fail("PageUp did not change the level")
	_key(KEY_PAGEDOWN)
	await _frames(3)

	_progress("Everything back, and forward again.")
	# Everything back, and forward again.
	_key(KEY_1)
	var steps := 0
	while not String(_doc.undo_label()).is_empty() and steps < 200:
		_key(KEY_Z, true)
		steps += 1
	await _frames(3)
	if _on(at + Vector2i(11, 7)) != 0 or _doc.zones().size() != zones_before or _doc.corner_height(corner) != height:
		return _fail("after %d undos something is still there" % steps)
	if _on(at + Vector2i(2, 2)) != 0 or _editor.view.has_node_for(npc):
		return _fail("undoing left things behind")
	while not String(_doc.redo_label()).is_empty():
		_key(KEY_Y, true)
	await _frames(3)
	if not await _until(func() -> bool: return _editor.view.settled()):
		return _fail("the view never settled after redo")
	if _on(at + Vector2i(2, 2)) == 0 or not _editor.view.has_node_for(npc):
		return _fail("redo did not bring everything back")
	_editor.camera.frame(clear.grow(2))
	_key(KEY_T)
	await _frames(20)
	await _shot("7_perspective")

	_progress("Leave and come back to the same view, then play from here.")
	# Leave and come back to the same view, then play from here.
	var view_was: Dictionary = _editor.camera.state()
	_key(KEY_F4)
	await _frames(2)
	if _world.editing_map() or not _world.map.visible:
		return _fail("F4 did not give the game back")
	await _shot("8_game_again")
	_key(KEY_F4)
	await _frames(2)
	if _editor.camera.state() != view_was:
		return _fail("coming back did not keep the view")
	# Saving writes the maps, so it is only done on a copy.
	if _on_a_copy():
		if not await _recovers():
			return
		# A crate that comes at a stage, and a person who leaves at it.
		var comes := at + Vector2i(2, 2)
		_doc.set_fields(_on(comes), {"var": "var.crossing", "from": 1})
		_doc.set_fields(npc, {"var": "var.crossing", "until": 1})
		if not _doc.problems().filter(func(p: Dictionary) -> bool: return p.severity == "error").is_empty():
			return _fail("a stage on a crate and a person is a problem: %s" % [_doc.problems()])
		var spot := at + Vector2i(13, 0)
		_move_to(spot)
		await _frames(2)
		_key(KEY_F5)
		if not await _until(func() -> bool: return not _world.editing_map() and _tile() == spot):
			return _fail("F5 did not stand us on %s (at %s; %s)" % [spot, _tile(), _editor.shell.message()])
		# The server put the new person in the world, and the game draws them.
		var called: String = _editor.definition(person).name
		var met := func() -> bool: return _world.npcs.values().any(func(d: Dictionary) -> bool: return d.name == called)
		if not await _until(met):
			return _fail("the person placed in the editor is not in the game")
		var stands := func() -> bool: return _world.map.targets().any(func(t: Dictionary) -> bool:
			return t.kind == "object" and Vector2i(t.x, t.y) == comes)
		var blocked := func() -> bool: return _world.map.library.collision_flags(comes, 0) & 1 != 0
		if not await _until(func() -> bool: return _world.map.settled()):
			return _fail("the game's view never settled after F5")
		if stands.call() or blocked.call():
			return _fail("a crate that comes at stage 1 is there at 0 (drawn %s, blocks %s)" % [stands.call(), blocked.call()])
		var alike := func() -> int:
			return _world.npcs.values().filter(func(d: Dictionary) -> bool: return d.name == called).size()
		var people: int = alike.call()
		_world.chat.submit_text("::var crossing 1")
		if not await _until(func() -> bool: return stands.call() and blocked.call()):
			return _fail("stage 1 did not bring the crate (drawn %s, blocks %s)" % [stands.call(), blocked.call()])
		if not await _until(func() -> bool: return alike.call() == people - 1):
			return _fail("of %d alike the one who leaves at stage 1 did not: %d" % [people, alike.call()])
		_world.chat.submit_text("::var crossing 0")
		if not await _until(func() -> bool: return alike.call() == people and not stands.call() and not blocked.call()):
			return _fail("going back to stage 0 did not undo it")
		# What was written reads back the same.
		var again: Object = ClassDB.instantiate("MapDocument")
		if not again.open(_world.content_path()):
			return _fail("the saved maps do not open: %s" % again.last_error())
		var saved: PackedInt64Array = again.pick(at + Vector2i(2, 2), 0)
		if saved.is_empty() or again.entry(saved[0]).key != crate:
			return _fail("the saved maps lack the crate")
		if not _doc.dirty().is_empty():
			return _fail("saving left the document dirty: %s" % [_doc.dirty()])
		_progress("The data editor.")
		var why: String = await DataSmoke.new(self, _world).run()
		if not why.is_empty():
			return _fail("data editor: " + why)
		_progress("The interface editor.")
		why = await UiSmoke.new(self, _world).run()
		if not why.is_empty():
			return _fail("interface editor: " + why)
	else:
		print("editor smoke: not saving: pass --content=<a copy of content/> to check save and play")
	if _failed:
		return
	print("editor smoke: slowest input %.1f ms" % _slowest)
	print("EDITOR_OK")
	conn.shutdown()
	get_tree().quit()

# ---- helpers ----

## The command palette, layers, scatter, the load meter, and what stays in hand from one pick to the next.
func _quick_ways(at: Vector2i, crate: String) -> bool:
	_progress("Finding commands and things by typing.")
	var state: RefCounted = _editor.state
	state.clear_brush()
	state.set_selection(PackedInt64Array())
	_key(KEY_P, true)
	await _frames(2)
	var found: Array = _editor.shell.get_children().filter(func(n: Node) -> bool: return n is CanvasLayer and n.get("shown") != null)
	if found.size() != 1:
		return _fail_here("Ctrl+P did not open the command palette")
	found[0].search.text = "lower w"
	found[0].refresh()
	await _shot("10_commands")
	if found[0].shown.is_empty() or found[0].shown[0].text != "Lower walls":
		return _fail_here("typing 'lower w' found %s" % [found[0].shown.slice(0, 3).map(func(s: Dictionary) -> String: return s.text)])
	var lowered: bool = _editor.view.lower_walls
	found[0].run_chosen()
	await _frames(2)
	if _editor.view.lower_walls == lowered or Dialogs.Modal.is_open():
		return _fail_here("the command did not run, or left the keys blocked")
	_editor.set_lower_walls(lowered)

	_progress("Turn and spacing.")
	state.set_brush({"type": "entry", "kind": "object", "key": crate, "rot": 0})
	_key(KEY_R)
	_editor.tools.place.set_spacing(3)
	var other := _catalogued("object", func(e: Dictionary) -> bool: return not e.wall and e.key != crate and e.width == 1 and e.length == 1)
	state.set_brush({"type": "entry", "kind": "object", "key": other, "rot": 0})
	if _editor.turns != 1 or _editor.tools.place.spacing != 1:
		return _fail_here("the next pick has turn %d and spacing %d, not 1 and 1" % [_editor.turns, _editor.tools.place.spacing])
	state.set_brush({"type": "entry", "kind": "object", "key": crate, "rot": 0})
	if _editor.tools.place.spacing != 3:
		return _fail_here("a thing's spacing was forgotten")
	_editor.tools.place.set_spacing(1)
	_key(KEY_ESCAPE)
	if _editor.turns != 0:
		return _fail_here("the turn outlived what was in hand")

	_progress("Strewing.")
	var clear := Rect2i(at + Vector2i(7, 1), Vector2i(6, 5))
	var before: int = _doc.in_rect(clear, 0, PackedStringArray()).size()
	state.set_tool("scatter")
	state.set_brush({"type": "entry", "kind": "object", "key": crate, "rot": 0})
	if state.tool != "scatter":
		return _fail_here("picking something left the scatter tool")
	_editor.tools.scatter.density = 60
	_editor.tools.scatter._rng.seed = 1  # by chance alone nothing lands once in some 500 runs
	_editor.size = 3
	_drag(at + Vector2i(8, 2), at + Vector2i(11, 4))
	await _frames(2)
	var strewn: PackedInt64Array = _doc.in_rect(clear, 0, PackedStringArray())
	await _shot("11_scatter")
	if strewn.size() <= before or not _doc.problems().filter(func(p: Dictionary) -> bool: return p.severity == "error").is_empty():
		return _fail_here("strewing left %d of %d, or an error: %s" % [strewn.size(), before, _doc.problems()])
	_key(KEY_Z, true)
	if _doc.in_rect(clear, 0, PackedStringArray()).size() != before:
		return _fail_here("one undo did not take back what was strewn")
	_editor.size = 1

	_progress("Layers.")
	state.set_tool("select")
	_key(KEY_ESCAPE)
	var tile := at + Vector2i(2, 2)
	var uid := _on(tile)
	var layer: String = state.layers.of(crate)
	_editor.view.apply_layers()
	state.set_selection(PackedInt64Array([uid]))
	state.layers.set_hidden(layer, true)
	if _editor.view._holder(uid).visible or not state.selection.is_empty() or _editor.all_at(_screen(Vector2(tile) + Vector2(0.5, 0.5))).has(uid):
		return _fail_here("a hidden crate is drawn, selected or found")
	state.layers.reset()
	state.layers.set_locked(layer, true)
	if not _editor.view._holder(uid).visible or _editor.all_at(_screen(Vector2(tile) + Vector2(0.5, 0.5))).has(uid):
		return _fail_here("a locked crate is not drawn, or is found")
	state.layers.reset()

	_progress("A model's mirror image.")
	var lopsided := Node3D.new()
	var arm := MeshInstance3D.new()
	arm.mesh = BoxMesh.new()
	arm.position.x = 1.0
	lopsided.add_child(arm)
	Models.flip(lopsided, 2)  # from the east tile of two to the west one
	if not (lopsided.transform * arm.position).is_equal_approx(Vector3.ZERO):
		return _fail_here("a flipped model stands at %s" % (lopsided.transform * arm.position))
	lopsided.free()

	_progress("What the square costs.")
	var meter: Control = _editor.shell.meter
	if not await _until(func() -> bool: return not meter.weighing()):
		return _fail_here("the load meter never finished weighing")
	var square := Grid.square_of(Vector2i(_editor.camera.focus_tile().floor()), 0)
	if meter.load_now.objects != _doc.square(Vector2i(square.x, square.y), 0).objects.size() or meter.load_now.triangles == 0:
		return _fail_here("the load meter reads %s" % [meter.load_now])
	return not _failed

func _fail_here(why: String) -> bool:
	_fail(why)
	return false

func _on_a_copy() -> bool:
	return Array(OS.get_cmdline_user_args()).any(func(a: String) -> bool: return a.begins_with("--content="))

## Every wall of the room has its strip, on the edge it stands on, from straight above; the strips follow undo and
## redo, show a doorway and a fence as such, and are not there in perspective.
func _wall_strips(area: Rect2i) -> bool:
	var view: Node3D = _editor.view
	await _frames(2)
	var rots := {}
	var walls: Array = Array(_doc.in_rect(area, 0, PackedStringArray(["object"]))).map(func(u: int) -> Dictionary: return _doc.entry(u)) \
			.filter(func(e: Dictionary) -> bool: return _editor.definition(e.key).wall)
	for entry: Dictionary in walls:
		rots[entry.rot] = true
		if view.wall_line(entry.tile, entry.rot) != "solid":
			_fail("no strip on the edge %d of the wall at %s" % [entry.rot, entry.tile])
			return false
	if rots.size() != 4:
		_fail("the room's walls stand on %d edges, not 4" % rots.size())
		return false
	var first: Dictionary = walls[0]
	_key(KEY_Z, true)
	if view.wall_line(first.tile, first.rot) != "":
		_fail("the strip stayed after its wall was undone")
		return false
	_key(KEY_Y, true)
	if view.wall_line(first.tile, first.rot) != "solid":
		_fail("the strip did not come back with its wall")
		return false
	# A doorway takes the place of the wall on its edge; then a fence beside the room.
	var fence_at := area.position + Vector2i(0, -1)
	for piece: Array in [["object.grey_doorway", first.tile, first.rot, "door"], ["object.grey_fence", fence_at, 2, "fence"]]:
		if _editor.definition(piece[0]).is_empty():
			continue
		_editor.state.apply(_doc.place([{"kind": "object", "key": piece[0], "level": 0, "tile": piece[1], "rot": piece[2]}]))
		if view.wall_line(piece[1], piece[2]) != piece[3]:
			_fail("%s is drawn as '%s', not as a %s" % [piece[0], view.wall_line(piece[1], piece[2]), piece[3]])
			return false
	await _shot("3a_wall_strips")
	for i in 2:
		_key(KEY_Z, true)
	_key(KEY_T)
	await _frames(2)
	var shown: String = view.wall_line(first.tile, first.rot)
	_key(KEY_T)
	await _frames(2)
	if shown != "":
		_fail("the strips show in perspective")
		return false
	return true

## A click finds what is seen, not the box round something bigger: a pole within the platform's box, from the side.
## Clicking again goes on to what is behind, `Alt` and a click lists it all, and what is outlined is what is chosen.
func _picks() -> bool:
	_progress("Clicking what is seen.")
	var state: RefCounted = _editor.state
	var view: Node3D = _editor.view
	# A square of its own, far from everything, so that nothing in the maps gets in the way.
	var ground := Rect2i(Vector2i(20, 20) * 64 + Vector2i(20, 20), Vector2i(24, 9))
	if not state.apply(_doc.create_region(Rect2i(20, 20, 1, 1), 0, "c")):
		_fail("no new square to try it on: %s" % _editor.shell.message())
		return false
	var deck_at := ground.position + Vector2i(2, 5)
	var pole_at := deck_at + Vector2i(5, -2)
	var tuft_at := deck_at + Vector2i(10, -5)
	state.apply(_doc.place([
		{"kind": "object", "key": "object.platform_rust", "level": 0, "tile": deck_at, "rot": 0},
		{"kind": "object", "key": "object.camera_pole", "level": 0, "tile": pole_at, "rot": 0},
		{"kind": "object", "key": "object.grass_tuft", "level": 0, "tile": tuft_at, "rot": 0}]))
	var tuft := _on(tuft_at)
	var deck := _on(deck_at)
	var pole := _on(pole_at)
	_editor.camera.frame(ground)
	_key(KEY_T)
	_key(KEY_1)
	await _frames(10)
	if not await _until(func() -> bool: return view.settled()):
		_fail("the new square never settled")
		return false
	var camera: Camera3D = _editor.camera.camera
	var stem := TileSpace.to_flat(Vector2(pole_at), 1.5)
	var on_pole := camera.unproject_position(stem)
	if view.box_of(deck).intersects_ray(camera.project_ray_origin(on_pole), camera.project_ray_normal(on_pole)) == null:
		_fail("the pole is not within the platform's box, which this is to check")
		return false
	state.set_selection(PackedInt64Array())
	_click_screen(on_pole)
	if state.selection != PackedInt64Array([pole]):
		_fail("clicking the pole chose %s" % [_names(state.selection)])
		return false
	await _frames(2)
	await _shot("2b_click_pole")
	var under: PackedInt64Array = _editor.all_at(on_pole)
	print("editor smoke: under the pole: %s" % [_names(under)])
	if not _editor._tag.visible or not _editor._tag.text.contains(_editor.name_of(under[1 % under.size()])):
		_fail("the tag at the pointer does not name what is behind: '%s'" % _editor._tag.text)
		return false
	# As many clicks as there are things go through them all, each once, and come back round.
	var seen := {pole: true}
	for i in under.size():
		_click_screen(on_pole)
		if state.selection.size() != 1 or (i < under.size() - 1 and seen.has(state.selection[0])):
			_fail("click %d on the same spot chose %s" % [i + 2, _names(state.selection)])
			return false
		seen[state.selection[0]] = true
	if state.selection != PackedInt64Array([pole]):
		_fail("clicking through did not come back to the pole")
		return false
	var on_deck := camera.unproject_position(TileSpace.to_flat(Vector2(deck_at) + Vector2(2, 0), 1.0))
	_click_screen(on_deck)
	if state.selection != PackedInt64Array([deck]):
		_fail("clicking the platform chose %s" % [_names(state.selection)])
		return false
	# What is drawn as one of a batch is found where it is drawn as well.
	if view.has_node_for(tuft):
		_fail("the tuft is not one of a batch, which this is to check")
		return false
	var on_tuft := camera.unproject_position(_drawn_blade("object.grass_tuft", tuft_at, camera))
	if view.under_rays([[camera.project_ray_origin(on_tuft), camera.project_ray_normal(on_tuft)]], 0) != PackedInt64Array([tuft]):
		_fail("the ray does not meet the grass")
		return false
	_click_screen(on_deck, true)
	await _frames(2)
	if not _editor.choices.visible or _editor.choices.item_count != _editor.all_at(on_deck).size():
		_fail("Alt and a click did not list what is there")
		return false
	await _shot("2c_choices")
	_editor.choices.hide()
	_key(KEY_T)
	for i in 2:
		_key(KEY_Z, true)
	state.set_selection(PackedInt64Array())
	return true

## The middle of the triangle of a batched kind that faces the camera most, from the batch as it is given to the
## renderer: the only one on its square, at `tile`. Without a window the renderer forgets where, so the tile must do.
func _drawn_blade(key: String, tile: Vector2i, camera: Camera3D) -> Vector3:
	var square := Grid.square_of(tile, 0)
	var best := 0.0
	var at := Vector3.INF
	for child: Node in _editor.view._built[square].get_children():
		if not child.has_meta("batch") or child.get_meta("batch") != key:
			continue
		var many: MultiMesh = child.multimesh
		var place: Transform3D = child.global_transform * many.get_instance_transform(0)
		if DisplayServer.get_name() == "headless":
			place = Transform3D(Basis(), TileSpace.to_flat(Vector2(tile)))
		var corners: PackedVector3Array = many.mesh.get_faces()
		for i in range(0, corners.size(), 3):
			var a := place * corners[i]
			var b := place * corners[i + 1]
			var c := place * corners[i + 2]
			var facing := absf((b - a).cross(c - a).dot(camera.global_basis.z))
			if facing > best:
				best = facing
				at = (a + b + c) / 3.0
	return at

func _names(uids: PackedInt64Array) -> Array:
	return Array(uids).map(func(u: int) -> String: return _editor.name_of(u))

func _click_screen(at: Vector2, alt := false) -> void:
	var move := InputEventMouseMotion.new()
	move.position = at
	_push(move)
	for pressed: bool in [true, false]:
		var event := InputEventMouseButton.new()
		event.button_index = MOUSE_BUTTON_LEFT
		event.pressed = pressed
		event.button_mask = MOUSE_BUTTON_MASK_LEFT if pressed else 0
		event.position = at
		event.alt_pressed = alt
		_push(event)

## With a renderer, the palette's first page has a picture for every model, made afresh: none of them blank.
func _thumbnails() -> bool:
	if DisplayServer.get_name() == "headless":
		return true
	var palette: Node = _editor.palette
	var thumbs: Node = palette.thumbs
	var usual: String = thumbs.cache_dir
	thumbs.cache_dir = "user://editor_smoke_thumbs/"
	_empty(thumbs.cache_dir)
	thumbs.forget_queue()
	await _until(func() -> bool: return thumbs.pending() == 0)
	thumbs._textures.clear()
	palette.refresh()
	await _frames(3)
	if not await _until(func() -> bool: return thumbs.pending() == 0):
		_fail("the palette's pictures never finished")
		return false
	var made := 0
	for row in palette.shown.size():
		var model: String = palette.shown[row].model
		if not thumbs._textures.has(model):
			continue
		var picture: Texture2D = thumbs._textures[model]
		# Some models hold no mesh at all and keep the drawn footprint.
		if picture == null:
			continue
		if picture.get_image().is_invisible() or palette.grid.get_item_icon(row) != picture:
			_fail("the palette's picture of %s is blank or not shown" % model)
			return false
		made += 1
	print("editor smoke: %d pictures made for the palette's first page" % made)
	_empty(thumbs.cache_dir)
	thumbs.cache_dir = usual
	if made < 6:
		_fail("only %d pictures on the palette's first page" % made)
		return false
	return true

static func _empty(folder: String) -> void:
	if not DirAccess.dir_exists_absolute(folder):
		return
	for file in DirAccess.get_files_at(folder):
		DirAccess.remove_absolute(folder.path_join(file))

## What one edit costs, edit plus redraw, against the budgets in `docs/design/map-editor.md`: printed, not judged,
## as a loaded machine would fail it for no fault of the code. Everything is undone again.
func _budget(at: Vector2i) -> void:
	_progress("What an edit costs.")
	var view: Node3D = _editor.view
	var square := Grid.square_of(at, 0)
	var data: Dictionary = _doc.square(Vector2i(square.x, square.y), 0)
	var counts := {}
	for placed: Dictionary in data.objects:
		counts[placed.key] = counts.get(placed.key, 0) + 1
	var plain := ""
	var named := "object.crate"
	for key: String in counts:
		if view._defs.has(key) and view._defs[key].get("parts") != null and counts[key] > counts.get(plain, 0):
			plain = key
	print("editor budget: the square holds %d objects; the commonest batched kind is %s (%d)" % [data.objects.size(), plain, counts.get(plain, 0)])
	var spot := at + Vector2i(3, 3)
	for kind: Array in [["crate", named], ["batched", plain]]:
		if String(kind[1]).is_empty():
			continue
		var placing := []
		var moving := []
		var erasing := []
		for i in 5:
			await _timed(placing, func() -> Dictionary: return _doc.place([{"kind": "object", "key": kind[1], "level": 0, "tile": spot}]))
			var uid := _on(spot)
			await _timed(moving, func() -> Dictionary: return _doc.move_by(PackedInt64Array([uid]), Vector2i(1, 0), 0))
			await _timed(erasing, func() -> Dictionary: return _doc.erase(PackedInt64Array([_on(spot + Vector2i(1, 0))])))
			for step in 3:
				_editor.state.undo()
		_report("place " + kind[0], placing)
		_report("move " + kind[0], moving)
		_report("erase " + kind[0], erasing)
	var wall := _catalogued("object", func(e: Dictionary) -> bool: return e.wall)
	var walls := []
	for i in 5:
		await _timed(walls, func() -> Dictionary: return _doc.place([{"kind": "object", "key": wall, "level": 0, "tile": spot + Vector2i(i, 0), "rot": 0}]))
	for i in 5:
		_editor.state.undo()
	_report("place wall", walls)
	var ground := []
	var surface: String = "c" if _doc.ground_at(spot, 0) != "c" else "g"
	_doc.begin("bench")
	for i in 8:
		var tiles: Array[Vector2i] = []
		tiles.assign(Grid.brush(spot + Vector2i(i, 0), 3))
		await _timed(ground, func() -> Dictionary: return _doc.paint_ground(tiles, 0, surface))
	_doc.commit()
	_editor.state.undo()
	_report("ground stroke step", ground)
	var heights := []
	_doc.begin("bench")
	for i in 8:
		var corners: Array[Vector2i] = [spot + Vector2i(i, 0), spot + Vector2i(i, 1)]
		await _timed(heights, func() -> Dictionary: return _doc.paint_height(corners, "add", 1))
	_doc.commit()
	view.flush()
	_editor.state.undo()
	view.flush()
	_report("height stroke step", heights)
	# The rest is once, not a median: what a release or a first edit costs.
	_doc.begin("bench")
	var wet: Array[Vector2i] = []
	wet.assign(Grid.brush(spot, 3))
	_editor.state.apply(_doc.paint_ground(wet, 0, "w"))
	_doc.commit()
	var key := Vector3i(square.x, square.y, 0)
	var started := Time.get_ticks_usec()
	view._redo_water(key)
	print("editor budget: a square's water, redrawn one a frame in a stroke that paints it %.1f ms" % _ms(started))
	started = Time.get_ticks_usec()
	_editor._refresh_document()
	print("editor budget: problems and status right after an edit %.1f ms (limit 30)" % _ms(started))
	_editor.state.undo()
	view.flush()
	view._land.clear()
	_doc.begin("bench")
	started = Time.get_ticks_usec()
	_editor.state.apply(_doc.paint_ground(wet, 0, surface))
	print("editor budget: first ground edit of a square %.1f ms" % _ms(started))
	_doc.commit()
	_editor.state.undo()
	var many: PackedInt64Array = _doc.in_rect(Rect2i(Vector2i(square.x, square.y) * 64, Vector2i(64, 64)), 0,
		PackedStringArray(["object"])).slice(0, 500)
	_editor.state.set_selection(many)
	started = Time.get_ticks_usec()
	var moved: Dictionary = _doc.move_by(many, Vector2i(1, 0), 0)
	var edit := _ms(started)
	started = Time.get_ticks_usec()
	var applied: bool = _editor.state.apply(moved)
	var apply := _ms(started)
	started = Time.get_ticks_usec()
	_editor._redraw()
	print("editor budget: move %d selected: edit %.1f  apply %.1f  outlines %.1f ms (limit 50 on release)%s" % [many.size(), edit,
		apply, _ms(started), "" if applied else "  REFUSED: " + String(moved.error)])
	if applied:
		_editor.state.undo()
	_editor.state.set_selection(PackedInt64Array())
	view.flush()
	_editor.all_at(_screen(at))
	started = Time.get_ticks_usec()
	for i in 50:
		_editor.all_at(_screen(Vector2(at) + Vector2(i % 10, i / 10) * 2.0))
	print("editor budget: finding what is under the pointer %.2f ms" % (_ms(started) / 50.0))

static func _ms(since: int) -> float:
	return (Time.get_ticks_usec() - since) / 1000.0

## Run `work` as an edit and add `[edit, apply, draw, next frame]` in ms to `into`.
func _timed(into: Array, work: Callable) -> void:
	var t0 := Time.get_ticks_usec()
	var delta: Dictionary = work.call()
	var t1 := Time.get_ticks_usec()
	_editor.state.apply(delta)
	var t2 := Time.get_ticks_usec()
	_editor._redraw()
	_editor._draw_due = false
	if _editor._grid_due:
		_editor._grid_due = false
		_editor._draw_grid()
		_editor._draw_marks()
	var t3 := Time.get_ticks_usec()
	# The rest of this frame and the next: where the renderer pays for what was made.
	await get_tree().process_frame
	await get_tree().process_frame
	into.append([(t1 - t0) / 1000.0, (t2 - t1) / 1000.0, (t3 - t2) / 1000.0, (Time.get_ticks_usec() - t3) / 1000.0])

## The median of each part.
func _report(what: String, runs: Array) -> void:
	var parts := []
	for i in 4:
		var values := runs.map(func(r: Array) -> float: return r[i])
		values.sort()
		parts.append(values[values.size() / 2])
	print("editor budget: %-20s edit %5.1f  apply %5.1f  draw %5.1f  = %5.1f ms   (two frames after %.1f)" % [what,
		parts[0], parts[1], parts[2], parts[0] + parts[1] + parts[2], parts[3]])

## The starter stamps into the stamp folder the run uses, so the author's folder is never written.
func _copy_starters(to: String) -> void:
	DirAccess.make_dir_recursive_absolute(to)
	var from := "res://areas/templates"
	for file in DirAccess.get_files_at(from):
		if file.ends_with(".json"):
			DirAccess.copy_absolute(from.path_join(file), to.path_join(file))

## As if the game had died here: a second editor on the same files is offered the unsaved work and takes it.
func _recovers() -> bool:
	_progress("Recovering unsaved work.")
	var state: RefCounted = _editor.state.get_script().new()
	state.doc = ClassDB.instantiate("MapDocument")
	state.content_dir = _editor.state.content_dir
	if not state.doc.open(_world.content_path()):
		_fail("a second document does not open: %s" % state.doc.last_error())
		return false
	var dialogs: Node = _editor.dialogs.get_script().new()
	add_child(dialogs)
	dialogs.setup(state)
	await _frames(3)
	if not is_instance_valid(dialogs.modal):
		_fail("the unsaved work was not offered back")
		return false
	await _shot("7b_recovery")
	for button: Button in dialogs.modal.buttons.get_children():
		if button.text == "Recover":
			button.pressed.emit()
			break
	await _frames(2)
	if state.doc.dirty() != _doc.dirty() or state.doc.zones() != _doc.zones():
		_fail("recovering gave %s, not %s" % [state.doc.dirty(), _doc.dirty()])
		return false
	dialogs.queue_free()
	await _frames(2)
	get_tree().auto_accept_quit = false  # as the editor's own dialogs had it
	return true

## Build a corner of everything a stamp holds, save it as one, read it back from disk and place it, plain and
## mirrored. Undone again at the end.
func _own_stamp(stamps: Stamps, clear: Rect2i, crate: String, wall: String, person: String) -> bool:
	var state: RefCounted = _editor.state
	var spot := _find_clear(6, 6)
	if spot.size == Vector2i.ZERO:
		_fail("no clear ground for a stamp")
		return false
	var from := spot.position
	var made: Dictionary = _doc.place([
		{"kind": "object", "key": crate, "level": 0, "tile": from + Vector2i(1, 1), "nudge": Vector2i(10, -5), "yaw": 0},
		{"kind": "object", "key": wall, "level": 0, "tile": from + Vector2i(1, 2), "rot": 0},
		{"kind": "npc", "key": person, "level": 0, "tile": from + Vector2i(3, 1),
			"route": [from + Vector2i(3, 3), from + Vector2i(4, 3)]},
	])
	if not state.apply(made):
		_fail("could not build what to stamp: %s" % made.error)
		return false
	state.set_selection(_doc.in_rect(spot, 0, PackedStringArray()))
	stamps.name_edit.text = "smoke corner"
	stamps.save_selection()
	var file: String = stamps.store.path_of("smoke corner")
	var written: Variant = JSON.parse_string(FileAccess.get_file_as_string(file))
	if not written is Dictionary or written.objects.size() != 2 or written.npcs.size() != 1 \
			or not written.npcs[0].route[0] is Array:
		_fail("the stamp on disk is wrong: %s" % [written])
		return false
	_key(KEY_Z, true)
	state.clear_brush()
	stamps.refresh()
	stamps.choose("smoke corner")
	if state.brush.get("type", "") != "clip":
		_fail("the saved stamp could not be chosen")
		return false
	var size := Vector2i(int(state.brush.clip.size[0]), int(state.brush.clip.size[1]))
	var target := _find_clear(6, 6)
	_editor.camera.frame(target.grow(3))
	await _frames(3)
	_click(target.position + size / 2)
	await _frames(2)
	var crates: PackedInt64Array = _doc.in_rect(target, 0, PackedStringArray(["object"]))
	var people: PackedInt64Array = _doc.in_rect(target, 0, PackedStringArray(["npc"]))
	if crates.size() != 2 or people.size() != 1:
		_fail("the stamp from disk put down %d objects and %d people (%s)" % [crates.size(), people.size(),
			_editor.shell.message()])
		return false
	var nudged := Array(crates).any(func(u: int) -> bool: return _doc.entry(u).get("nudge") == Vector2i(10, -5))
	var them: Dictionary = _doc.entry(people[0])
	if not nudged or them.route.size() != 2 or them.route[0] - them.tile != Vector2i(0, 2):
		_fail("the stamp lost its nudge or route: %s" % [them])
		return false
	_key(KEY_Z, true)
	stamps.chosen = {}
	stamps.choose("smoke corner")
	var mirrored: Dictionary = stamps.store.mirrored(state.brush.clip, true, func(_key_of: String) -> Vector2i: return Vector2i.ONE)
	state.set_brush({"type": "clip", "clip": mirrored})
	_click(target.position + size / 2)
	await _frames(2)
	if _doc.in_rect(target, 0, PackedStringArray()).size() != 3:
		_fail("the mirrored stamp did not land (%s)" % _editor.shell.message())
		return false
	_key(KEY_Z, true)
	_key(KEY_ESCAPE)
	DirAccess.remove_absolute(file)
	return true

## Says where the run has got to, so that a hang or a script error can be placed.
func _progress(step: String) -> void:
	print("editor smoke: [%d ms] %s   (slowest input %.0f ms, frame %.0f ms %s)" % [Time.get_ticks_msec(), step, _slowest_here, _slow_frame, _slow_what])
	_slowest_here = 0.0
	_slow_frame = 0.0

func _tile() -> Vector2i:
	var at: Vector2 = _world.conn.entity_position(_world.conn.own_id())
	return Vector2i(at.round())

func _catalogued(kind: String, wanted: Callable) -> String:
	var found: Array = _doc.catalogue().filter(func(e: Dictionary) -> bool: return e.kind == kind and wanted.call(e))
	found.sort_custom(func(a: Dictionary, b: Dictionary) -> bool: return a.key < b.key)
	for preferred: String in ["object.crate", "object.grey_room_wall"]:
		for entry: Dictionary in found:
			if entry.key == preferred:
				return preferred
	return "" if found.is_empty() else found[0].key

## A `width` x `height` rectangle near the spawn with ground, nothing on it, and no hills.
func _find_clear(width: int, height: int) -> Rect2i:
	for ring in range(0, 240, 2):
		for dx in range(-ring, ring + 1, 2):
			for dy in range(-ring, ring + 1, 2):
				if maxi(absi(dx), absi(dy)) != ring:
					continue
				var rect := Rect2i(Vector2i(32, 23) + Vector2i(dx, dy), Vector2i(width, height))
				# The ground first: it is far the cheaper of the two to ask.
				if Grid.rect_tiles(rect).all(func(t: Vector2i) -> bool:
						return _doc.ground_at(t, 0) != "." and _doc.ground_at(t, 0) != "w" and _doc.corner_height(t) == 0) \
						and _doc.in_rect(rect.grow(1), 0, PackedStringArray()).is_empty():
					return rect
	return Rect2i()

func _on(tile: Vector2i) -> int:
	var there: PackedInt64Array = _doc.pick(tile, 0)
	return there[0] if not there.is_empty() else 0

func _walls(area: Rect2i) -> int:
	var count := 0
	for uid: int in _doc.in_rect(area, 0, PackedStringArray(["object"])):
		var entry: Dictionary = _doc.entry(uid)
		if _editor.definition(entry.key).wall:
			count += 1
	return count

func _screen(point: Vector2) -> Vector2:
	var lift := TileSpace.ground(point)
	return _editor.camera.camera.unproject_position(Vector3(point.x, lift, -point.y))

func _mouse(point: Vector2, pressed: bool, shift := false) -> void:
	var event := InputEventMouseButton.new()
	event.button_index = MOUSE_BUTTON_LEFT
	event.pressed = pressed
	event.button_mask = MOUSE_BUTTON_MASK_LEFT if pressed else 0
	event.position = _screen(point)
	event.shift_pressed = shift
	_push(event)

func _motion(point: Vector2, mask: int) -> void:
	var event := InputEventMouseMotion.new()
	event.position = _screen(point)
	event.button_mask = mask
	_push(event)

func _push(event: InputEvent) -> void:
	var started := Time.get_ticks_usec()
	get_viewport().push_input(event, true)
	var took := (Time.get_ticks_usec() - started) / 1000.0
	_slowest = maxf(_slowest, took)
	if took > _slowest_here:
		_slowest_here = took
		_slow_what = event.as_text()

func _move_to(tile: Vector2i) -> void:
	_motion(Vector2(tile) + Vector2(0.5, 0.5), 0)

func _click_point(point: Vector2) -> void:
	_motion(point, 0)
	_mouse(point, true)
	_mouse(point, false)

func _click(tile: Vector2i) -> void:
	_click_point(Vector2(tile) + Vector2(0.5, 0.5))

func _drag_points(from: Vector2, to: Vector2, shift := false) -> void:
	_motion(from, 0)
	_mouse(from, true, shift)
	_motion(from.lerp(to, 0.5), MOUSE_BUTTON_MASK_LEFT)
	_motion(to, MOUSE_BUTTON_MASK_LEFT)
	_mouse(to, false, shift)

func _drag(from: Vector2i, to: Vector2i, shift := false) -> void:
	_drag_points(Vector2(from) + Vector2(0.5, 0.5), Vector2(to) + Vector2(0.5, 0.5), shift)

func _drag_corners(from: Vector2i, to: Vector2i) -> void:
	_drag_points(Vector2(from), Vector2(to))

func _key(code: Key, control := false, shift := false) -> void:
	var event := InputEventKey.new()
	event.keycode = code
	event.physical_keycode = code
	event.ctrl_pressed = control
	event.shift_pressed = shift
	event.pressed = true
	_push(event)
	var up := event.duplicate()
	up.pressed = false
	_push(up)

func _shot(name: String) -> void:
	if _shots.is_empty() or DisplayServer.get_name() == "headless":
		return
	await _frames(12)
	await RenderingServer.frame_post_draw
	get_viewport().get_texture().get_image().save_png(_shots.path_join(name + ".png"))

func _frames(count: int) -> void:
	for i in count:
		var started := Time.get_ticks_usec()
		await get_tree().process_frame
		_slow_frame = maxf(_slow_frame, (Time.get_ticks_usec() - started) / 1000.0)

func _until(condition: Callable) -> bool:
	var deadline := Time.get_ticks_msec() + TIMEOUT_MS
	while not condition.call():
		if Time.get_ticks_msec() > deadline:
			return false
		await get_tree().process_frame
	return true

func _fail(why: String) -> void:
	_failed = true
	print("EDITOR_FAIL:", why)
	if _world != null:
		_world.conn.shutdown()
	get_tree().quit(1)
