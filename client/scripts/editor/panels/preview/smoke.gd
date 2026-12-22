extends SceneTree
## Drives every panel over the stand-in document and real content:
## `godot --headless --path client -s res://scripts/editor/panels/preview/smoke.gd`.
## Prints `EDITOR_PANELS_OK:<checks>` or a `EDITOR_PANELS_FAIL:` line for each failure. Writes only under `user://`.

const DIR := "res://scripts/editor/panels/"
const TEMP := "user://editor_panels_smoke/"

var _checks := 0
var _failures := 0

func _initialize() -> void:
	_run.call_deferred()

func _check(ok: bool, what: String) -> void:
	_checks += 1
	if not ok:
		_failures += 1
		print("EDITOR_PANELS_FAIL: ", what)

func _make(script: String) -> Variant:
	return load(DIR + script).new()

func _run() -> void:
	DirAccess.make_dir_recursive_absolute(TEMP + "stamps")
	for file in DirAccess.get_files_at(TEMP + "stamps"):
		DirAccess.remove_absolute(TEMP + "stamps/" + file)
	DirAccess.remove_absolute(TEMP + "palette.json")
	var state = _make("preview/stand_in_state.gd")
	var host := Control.new()
	host.size = Vector2(1280, 720)
	root.add_child(host)
	await process_frame
	await _palette(state, host)
	await _stamps(state, host)
	_mirroring()
	await _inspector(state, host)
	await _dialogs(state, host)
	await _problems_maps_stage(state, host)
	if _failures == 0:
		print("EDITOR_PANELS_OK:", _checks)
	quit(1 if _failures else 0)

func _crate(state) -> int:
	for uid: int in state.doc.entries:
		if state.doc.entries[uid].key == "object.crate":
			return uid
	return 0

func _palette(state, host: Control) -> void:
	var palette = _make("palette_panel.gd")
	host.add_child(palette)
	palette.size = Vector2(264, 720)
	palette.setup(state, TEMP + "palette.json")
	await process_frame
	var cat = palette.catalogue
	for kind: String in cat.KINDS:
		_check(not cat.search("", kind).is_empty(), "no %s in the catalogue" % kind)
	_check(palette.grid.item_count == palette.shown.size() and palette.shown.size() > 100, "the grid holds the objects")
	palette.search.text = "crat"
	palette.refresh()
	_check(palette.shown.any(func(e: Dictionary) -> bool: return e.key == "object.crate"), "search finds the crate")
	palette.pick_first()
	_check(state.brush.get("type") == "entry" and state.brush.key == palette.shown[0].key, "Enter picks the first")
	_check(palette.lists.recent.front() == state.brush.key, "a picked key is recent")
	palette.search.text = ""
	palette.toggle_favourite("object.crate")
	palette.set_category(palette.FAVOURITES)
	_check(palette.shown.size() == 1 and palette.shown[0].key == "object.crate", "favourites show the favourite")
	var lists = _make("user_lists.gd")
	lists.load_from(TEMP + "palette.json")
	_check(lists.is_favourite("object.crate") and not lists.recent.is_empty(), "favourites and recents are kept")
	palette.set_category("")
	palette.set_kind("npc")
	_check(not palette.shown.is_empty() and palette.shown.all(func(e: Dictionary) -> bool: return e.kind == "npc"), "People tab")
	state.set_brush({"type": "entry", "kind": "npc", "key": palette.shown[3].key, "rot": 0})
	_check(palette.grid.get_selected_items() == PackedInt32Array([3]), "a brush from elsewhere is shown as chosen")
	palette.queue_free()

func _stamps(state, host: Control) -> void:
	var panel = _make("stamps_panel.gd")
	host.add_child(panel)
	panel.setup(state, TEMP + "stamps")
	var uid := _crate(state)
	state.doc.set_fields(uid, {"nudge": Vector2i(10, -5), "yaw": 7, "var": "var.crossing", "from": 2})
	state.set_selection(PackedInt64Array([uid]))
	panel.name_edit.text = "Smoke stack"
	panel.save_selection()
	_check(panel.stamps.size() == 1, "the selection is saved as a stamp")
	panel.choose("Smoke stack")
	var back: Dictionary = panel.chosen.objects[0]
	_check(back.nudge == Vector2i(10, -5) and back.yaw == 7 and back.from == 2 and back.dx == 0, "a stamp reads back as saved")
	_check(state.brush.get("type") == "clip", "choosing a stamp makes it the brush")
	panel._east_west.button_pressed = true
	_check(state.brush.clip.objects[0].nudge == Vector2i(-10, -5), "mirrored in hand")
	panel._east_west.button_pressed = false
	panel.save_selection()
	_check(panel._armed == "overwrite", "saving over a stamp asks first")
	panel.save_selection()
	_check(panel.stamps.size() == 1, "and then replaces it")
	panel.choose("Smoke stack")
	panel.name_edit.text = "Smoke pile"
	panel.rename_chosen()
	_check(panel.store.has("Smoke pile") and not panel.store.has("Smoke stack"), "rename")
	panel.delete_chosen()
	_check(panel.store.has("Smoke pile"), "one click does not delete")
	panel.delete_chosen()
	_check(not panel.store.has("Smoke pile") and state.brush.is_empty(), "two clicks delete")
	panel.queue_free()
	await process_frame

## The spec's rule: a mirrored footprint is the reflected tile set, and mirroring twice changes nothing.
func _mirroring() -> void:
	var Store: GDScript = load(DIR + "stamp_store.gd")
	var doc = _make("preview/stand_in_doc.gd")
	for size: Vector2i in [Vector2i(1, 1), Vector2i(3, 1), Vector2i(2, 3)]:
		doc.cat.set_entries([{"kind": "object", "key": "k", "name": "k", "category": "", "width": size.x, "length": size.y}])
		var size_of := func(_key: String) -> Vector2i: return size
		for rot in 4:
			var clip := {"size": [9, 7], "objects": [{"key": "k", "dx": 4, "dy": 3, "rot": rot, "yaw": 5}], "npcs": [],
				"items": [{"key": "i", "dx": 1, "dy": 0}], "ground": ["gd", "cm"]}
			for east_west: bool in [true, false]:
				var made: Dictionary = Store.mirrored(clip, east_west, size_of)
				var want: Array = doc.footprint("k", Vector2i(4, 3), rot).map(func(t: Vector2i) -> Vector2i:
					return Vector2i(8 - t.x, t.y) if east_west else Vector2i(t.x, 6 - t.y))
				var got: Array = Array(doc.footprint("k", Vector2i(made.objects[0].dx, made.objects[0].dy), made.objects[0].rot))
				want.sort()
				got.sort()
				_check(want == got, "footprint %s turn %d mirrored %s: %s, not %s" % [size, rot, east_west, got, want])
				_check(Store.mirrored(made, east_west, size_of) == clip, "mirroring twice, %s turn %d" % [size, rot])

func _inspector(state, host: Control) -> void:
	var panel = _make("inspector_panel.gd")
	host.add_child(panel)
	panel.setup(state)
	var uid := _crate(state)
	state.set_selection(PackedInt64Array([uid]))
	await process_frame
	await process_frame
	_check(panel.body.get_child_count() > 10, "the inspector shows one entry's fields")
	var tile: Vector2i = state.doc.entry(uid).tile
	panel._move(PackedInt64Array([uid]), Vector2i(2, 0), 0)
	_check(state.doc.entry(uid).tile == tile + Vector2i(2, 0), "move")
	var two := PackedInt64Array([uid, state.doc.place([{"kind": "object", "key": "object.crate", "tile": tile,
		"level": 0, "rot": 0}]).squares[0].added[0].uid])
	state.set_selection(two)
	panel._each("x", panel.selected(), func(_e: Dictionary) -> Dictionary: return {"var": "var.crossing", "from": 1})
	_check(state.doc.entry(two[1]).get("var") == "var.crossing" and state.doc.entry(two[0]).get("from") == 1, "a field on all")
	panel._each("x", panel.selected(), func(_e: Dictionary) -> Dictionary: return {"var": null, "from": null})
	_check(not state.doc.entry(two[1]).has("var"), "null clears a condition")
	panel._turn_group(panel.selected())
	state.set_brush({"type": "entry", "kind": "object", "key": "object.bench", "rot": 0})
	panel.swap_for_brush(two)
	_check(state.selection.size() == 2 and state.doc.entry(state.selection[0]).key == "object.bench"
		and state.doc.entry(two[0]).is_empty(), "swap for the brush")
	await process_frame
	await process_frame
	panel.queue_free()

func _press(dialogs, text: String) -> bool:
	if not is_instance_valid(dialogs.modal):
		return false
	for button: Button in dialogs.modal.buttons.get_children():
		if button.text == text:
			button.pressed.emit()
			return true
	return false

func _dialogs(state, host: Control) -> void:
	var dialogs = load(DIR + "dialogs.gd").for_state(state, host)
	var Modal: GDScript = load(DIR + "modal.gd")
	var written: Array = []
	dialogs.saved.connect(func(files: PackedStringArray) -> void: written.append(files))
	dialogs.save()
	_check(written.size() == 1 and state.doc.dirty().is_empty(), "save writes and says so")
	var left := [0]
	var leave := func() -> void: left[0] += 1
	dialogs.guard(leave)
	_check(left[0] == 1, "nothing unsaved: leave at once")
	state.doc.set_fields(_crate(state), {"yaw": 3})
	dialogs.guard(leave)
	_check(left[0] == 1 and _press(dialogs, "Cancel") and left[0] == 1, "unsaved: asks, and Cancel stays")
	dialogs.guard(leave)
	_check(_press(dialogs, "Save") and left[0] == 2 and written.size() == 2, "Save and leave")
	state.doc.set_fields(_crate(state), {"yaw": 4})
	state.doc.save_result = "errors"
	dialogs.save()
	_check(written.size() == 2 and _press(dialogs, "Save anyway") and written.size() == 3, "errors ask, then save")
	state.doc.set_fields(_crate(state), {"yaw": 5})
	state.doc.save_result = "conflicts"
	dialogs.save()
	_check(written.size() == 3 and _press(dialogs, "Overwrite") and written.size() == 4, "a conflict can be written over")
	_check(_press(dialogs, "OK"), "the backup is shown")
	state.doc.set_fields(_crate(state), {"yaw": 6})
	state.doc.save_result = "conflicts"
	dialogs.save()
	_check(_press(dialogs, "Reload from disk") and state.doc.dirty().is_empty() and written.size() == 4, "or reloaded")
	state.doc.recovery_offer = {"when": "now", "squares": [Vector3i.ZERO], "stale": false}
	dialogs.offer_recovery()
	_check(_press(dialogs, "Recover") and state.doc.recovery_offer.is_empty(), "recovery")
	var crate := _crate(state)
	dialogs.replace_all("object.crate")
	await process_frame
	var list: ItemList = dialogs.modal.find_children("*", "ItemList", true, false)[0]
	_check(list.item_count > 0 and _press(dialogs, "Replace") and state.doc.entry(crate).key != "object.crate",
		"replace all")
	var before: int = state.doc.squares().size()
	dialogs.new_region(Rect2i(30, 30, 2, 2), 1)
	_check(_press(dialogs, "Create") and state.doc.squares().size() == before + 4, "new region")
	await process_frame
	await process_frame
	_check(not Modal.is_open(), "every question closes")

func _problems_maps_stage(state, host: Control) -> void:
	var problems = _make("problems_panel.gd")
	host.add_child(problems)
	problems.setup(state)
	var npc := 0
	for uid: int in state.doc.entries:
		if state.doc.entries[uid].kind == "npc":
			npc = uid
			break
	state.doc.set_fields(npc, {"var": "var.crossing", "from": 4, "until": 2})
	problems.refresh()
	_check(problems.errors == 1 and not problems.first_error().is_empty(), "a bad range is listed")
	problems.jump(problems.first_error())
	_check(state.selection == PackedInt64Array([npc]) and state.flown.back()[0] == state.doc.entry(npc).tile, "click flies there")

	var maps = _make("maps_panel.gd")
	host.add_child(maps)
	maps.size = Vector2(252, 300)
	maps.setup(state)
	await process_frame
	await process_frame
	var overview = maps.overview
	var at: Vector2 = overview.rect_of(Vector2i(0, 0)).get_center()
	_check(overview.at_point(at) == Vector2i(0, 0), "a point on the overview is its square")
	var click := InputEventMouseButton.new()
	click.button_index = MOUSE_BUTTON_LEFT
	click.pressed = true
	click.position = at
	overview._gui_input(click)
	_check(state.flown.back()[0] == Vector2i(32, 32), "clicking a square goes there")
	maps.go_level(-1)
	_check(state.level == -1 and not maps._new_level.disabled, "a level with no square offers one")
	maps.create_here()
	_check(state.doc.squares().has(Vector3i(0, 0, -1)), "and creates it")
	maps.go_level(0)

	var stage = _make("stage_list.gd")
	host.add_child(stage)
	stage.setup(state)
	state.set_brush({"type": "entry", "kind": "object", "key": "object.bench", "rot": 0})
	stage.choose("var.crossing", 2)
	_check(state.brush.get("var") == "var.crossing" and state.brush.get("from") == 2, "new entries get the stage's from")
	stage.choose("var.crossing", 3)
	_check(state.brush.get("from") == 3, "and follow the stage")
	stage.choose("", null)
	_check(not state.brush.has("var"), "and lose it at All")
	var entry := {"var": "var.crossing", "from": 2, "until": 4}
	_check([1, 2, 3, 4].map(func(v: int) -> bool: return stage.shows(entry, "var.crossing", v)) == [false, true, true, false],
		"there from From and below Until")
