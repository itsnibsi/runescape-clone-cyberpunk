extends "res://scripts/editor/editor_smoke.gd"
## Does a job in the editor from a list of steps, as a person would: real clicks, keys and typing. For timing how many
## steps a job takes, and for pictures of the editor in use. `studio drive <file>` runs it on a copy of the content
## kept in `target/drive/`; it never touches the author's.
##
## One step a line, `#` starts a comment. Points are tiles; `+x,y` counts from `origin`.
##   origin 10,520          at 32,23            stand there first (before F4)
##   key ctrl+S             type some words     click 3,4 [shift|alt|ctrl|right]
##   drag 1,1 6,1 [shift]   corners 1,1 5,5     from tile corner to tile corner
##   press Save             the visible button, tick box, tab, list row or menu item with that text, or an icon with that tooltip
##   pickfrom Label > Item  the choice `Item` of the list that follows `Label`, or shows it
##   look 10,520 14 [top]   the camera there, about so many tiles across; not counted
##   shot name              wait 0.5            size 1280x720
##   expect text            somewhere on the screen; `expect not text`
##   say ::var pump 1       a chat line; not counted
##   point Old Tamsin       the pointer over someone in the game, by name
##   talk Old Tamsin        a click on them in the game
##   use Cooked canal fish  a click on it in the inventory; `on Cookfire` a click on the nearest thing of that name
##   caret 7 words          in the script shown: select `words` on line 7, so that typing replaces them
##   outside data/shops.toml | old | new    another program changes that file of the copy; not counted
## Ends with `DRIVE_OK steps=<n> clicks=<n> keys=<n> typed=<n> seconds=<s>` or `EDITOR_FAIL:line <n>: <why>`.

const PointerButton := {"left": MOUSE_BUTTON_LEFT, "right": MOUSE_BUTTON_RIGHT}

var _origin := Vector2i.ZERO
var _counts := {"clicks": 0, "keys": 0, "typed": 0}
var _line := 0

func run(args: PackedStringArray) -> void:
	get_tree().root.size = Vector2i(1600, 900)
	var file := ""
	for argument in args:
		if argument.begins_with("--editor-shots="):
			_shots = argument.trim_prefix("--editor-shots=")
		if argument.begins_with("--editor-drive="):
			file = argument.trim_prefix("--editor-drive=")
		if argument.begins_with("--editor-stamps="):
			_copy_starters(argument.trim_prefix("--editor-stamps="))
	if not FileAccess.file_exists(file):
		return _fail("no steps at %s" % file)
	_world = load("res://scripts/world_view.gd").new()
	_world.db_path = ":memory:"
	_world.player_name = "Driver"
	add_child(_world)
	var conn: Node = _world.conn
	if not await _until(func() -> bool: return conn.own_id() >= 0 and _world.views.has(conn.own_id())):
		return _fail("no own entity view (%s)" % conn.last_error())
	await _until(func() -> bool: return not _world.riding and not _world.rig.locked and not _world.cinema.active)
	await _frames(10)
	var began := Time.get_ticks_msec()
	var steps := 0
	for text: String in FileAccess.get_file_as_string(file).split("\n"):
		_line += 1
		text = text.strip_edges()
		if text.is_empty() or text.begins_with("#"):
			continue
		var why: String = await _step(text)
		if why.is_empty() and _editor == null and _world.editor != null and _world.editor.active:
			_editor = _world.editor
			_doc = _editor.doc
			if not await _until(func() -> bool: return _editor.view.settled()):
				why = "the editor's view never settled"
		await _frames(2)
		if not why.is_empty():
			await _shot("failed")
			return _fail("line %d (%s): %s" % [_line, text, why])
		steps += 1
	print("DRIVE_OK steps=%d clicks=%d keys=%d typed=%d seconds=%.1f" % [steps, _counts.clicks, _counts.keys, _counts.typed,
		(Time.get_ticks_msec() - began) / 1000.0])
	_world.conn.shutdown()
	get_tree().quit(0)

func _step(text: String) -> String:
	var words := text.split(" ", false)
	var rest := text.substr(words[0].length()).strip_edges()
	match words[0]:
		"origin":
			_origin = _pair(rest)
		"at":
			var to := _pair(rest)
			_world.chat.submit_text("::tele %d %d" % [to.x, to.y])
			if not await _until(func() -> bool: return _tile() == to):
				return "never got to %s" % to
			await _frames(30)
		"key":
			return await _press_key(rest)
		"type":
			for letter in rest:
				var event := InputEventKey.new()
				event.unicode = letter.unicode_at(0)
				event.pressed = true
				_push(event)
			_counts.typed += rest.length()
		"click":
			_counts.clicks += 1
			_click_at(Vector2(_tile_of(words[1])) + Vector2(0.5, 0.5), words.slice(2))
		"drag":
			_counts.clicks += 1
			_drag(_tile_of(words[1]), _tile_of(words[2]), "shift" in words)
		"corners":
			_counts.clicks += 1
			_drag_corners(_tile_of(words[1]), _tile_of(words[2]))
		"press":
			_counts.clicks += 1
			return await _press_text(rest)
		"pickfrom":
			_counts.clicks += 2
			return _pick_from(rest.get_slice(">", 0).strip_edges(), rest.get_slice(">", 1).strip_edges())
		"look":
			var at := _tile_of(words[1])
			var across := int(words[2])
			_editor.camera.frame(Rect2i(at - Vector2i.ONE * (across / 2), Vector2i.ONE * across))
			if _editor.camera.top != ("top" in words):
				_editor.camera.toggle_top()
			await _frames(5)
			await _until(func() -> bool: return _editor.view.settled())
		"shot":
			await _shot(rest)
		"wait":
			await get_tree().create_timer(float(rest)).timeout
		"size":
			get_tree().root.size = Vector2i(int(rest.get_slice("x", 0)), int(rest.get_slice("x", 1)))
			await _frames(5)
		"say":
			_world.chat.submit_text(rest)
			await _frames(30)
		"point", "talk":
			return await _at_person(rest, words[0] == "talk")
		"use":
			return _click_carried(rest)
		"on":
			return _click_thing(rest)
		"caret":
			_counts.clicks += 1
			return _select_in_script(int(words[1]), rest.substr(words[1].length()).strip_edges())
		"outside":
			return _change_outside(rest.split("|"))
		"expect":
			var none := rest.begins_with("not ")
			var wanted := rest.trim_prefix("not ")
			var there := await _shown(wanted, 0 if none else 5000)
			if there == none:
				return "%s on the screen" % ("still" if none else "nowhere")
		_:
			return "no such step"
	return ""

func _at_person(called: String, click: bool) -> String:
	var me: Vector3 = _world.views[_world.conn.own_id()].position
	var near: Array = _world.npcs.keys().filter(func(id: int) -> bool:
		return _world.npcs[id].name == called and _world.views.has(id))
	near.sort_custom(func(a: int, b: int) -> bool:
		return me.distance_squared_to(_world.views[a].position) < me.distance_squared_to(_world.views[b].position))
	for id: int in near.slice(0, 1):
		var at: Vector2 = _world.rig.camera.unproject_position(_world.views[id].position + Vector3.UP * 0.9)
		get_viewport().warp_mouse(at)
		var over := InputEventMouseMotion.new()
		over.position = at
		over.global_position = at
		_push(over)
		await _frames(3)
		if click:
			_counts.clicks += 1
			_click_screen_with(at, [])
		return ""
	return "nobody of that name is about"

func _click_carried(called: String) -> String:
	var bag: Control = _world.slot_panels.inventory
	for slot: int in bag.items:
		if _world._library.item(bag.items[slot].item).name == called:
			_counts.clicks += 1
			_click_screen_with(bag.slot_rect(slot).get_center(), [])
			return ""
	return "nothing of that name is carried"

func _click_thing(called: String) -> String:
	var me: Vector3 = _world.views[_world.conn.own_id()].position
	var things: Array = _world.map.targets().filter(func(t: Dictionary) -> bool: return t.name == called)
	things.sort_custom(func(a: Dictionary, b: Dictionary) -> bool:
		return me.distance_squared_to(a.bounds.get_center()) < me.distance_squared_to(b.bounds.get_center()))
	if things.is_empty():
		return "nothing of that name is about"
	_counts.clicks += 1
	_click_screen_with(_world.rig.camera.unproject_position(things[0].bounds.get_center()), [])
	return ""

func _select_in_script(line: int, what: String) -> String:
	for edit: Control in _controls():
		if edit is CodeEdit:
			var from: int = edit.get_line(line - 1).find(what)
			if from < 0:
				return "line %d is: %s" % [line, edit.get_line(line - 1)]
			edit.grab_focus()
			edit.select(line - 1, from, line - 1, from + what.length())
			return ""
	return "no script is shown"

func _change_outside(parts: PackedStringArray) -> String:
	var path: String = _world.content_path().path_join(parts[0].strip_edges())
	var text := FileAccess.get_file_as_string(path)
	if parts.size() != 3 or not text.contains(parts[1].strip_edges()):
		return "%s does not have that" % path
	var file := FileAccess.open(path, FileAccess.WRITE)
	file.store_string(text.replace(parts[1].strip_edges(), parts[2].strip_edges()))
	return ""

static func _pair(text: String) -> Vector2i:
	return Vector2i(int(text.get_slice(",", 0)), int(text.get_slice(",", 1)))

func _tile_of(text: String) -> Vector2i:
	return _origin + _pair(text.substr(1)) if text.begins_with("+") else _pair(text)

func _press_key(text: String) -> String:
	_counts.keys += 1
	var event := InputEventKey.new()
	for part in text.split("+"):
		match part.to_lower():
			"ctrl": event.ctrl_pressed = true
			"shift": event.shift_pressed = true
			"alt": event.alt_pressed = true
			_:
				event.keycode = OS.find_keycode_from_string(part)
	if event.keycode == KEY_NONE:
		return "no such key"
	event.physical_keycode = event.keycode
	event.pressed = true
	_push(event)
	var up := event.duplicate()
	up.pressed = false
	_push(up)
	await _frames(2)
	return ""

func _click_at(point: Vector2, with: PackedStringArray) -> void:
	_motion(point, 0)
	_click_screen_with(_screen(point), with)

func _click_screen_with(at: Vector2, with: PackedStringArray) -> void:
	for pressed: bool in [true, false]:
		var event := InputEventMouseButton.new()
		event.button_index = PointerButton["right" if "right" in with else "left"]
		event.pressed = pressed
		event.position = at
		event.global_position = at
		event.shift_pressed = "shift" in with
		event.alt_pressed = "alt" in with
		event.ctrl_pressed = "ctrl" in with
		_push(event)

## Everything on the screen that is a Control, windows' contents included.
func _controls() -> Array:
	return get_tree().root.find_children("*", "Control", true, false).filter(
		func(c: Control) -> bool: return c.is_visible_in_tree())

static func _text_of(control: Control) -> String:
	for field: String in ["text", "title"]:
		if control.get(field) is String:
			return control.get(field)
	return ""

func _press_text(wanted: String) -> String:
	for popup: Node in get_tree().root.find_children("*", "PopupMenu", true, false):
		if popup.visible:
			for i: int in popup.item_count:
				if popup.get_item_text(i) == wanted or popup.get_item_text(i).begins_with(wanted):
					popup.hide()
					popup.id_pressed.emit(popup.get_item_id(i))
					popup.index_pressed.emit(i)
					return ""
	var found := _controls()
	# A row that is a button with its words in labels of its own.
	for control: Control in found:
		if control is BaseButton and _text_of(control).is_empty() \
				and control.find_children("*", "Label", true, false).any(func(l: Label) -> bool: return l.text == wanted):
			return "it is greyed out" if control.disabled else await _hit(control, control.size / 2.0)
	# An icon, by its tooltip.
	for control: Control in found:
		if control.tooltip_text == wanted and not wanted.is_empty():
			return "it is greyed out" if control is BaseButton and control.disabled else await _hit(control, control.size / 2.0)
	for exact: bool in [true, false]:
		for control: Control in found:
			if control is MenuButton and _text_of(control) == wanted:
				control.show_popup()
				return ""
			if control is BaseButton and (_text_of(control) == wanted or not exact and _text_of(control).begins_with(wanted)):
				if control.disabled:
					return "it is greyed out"
				return await _hit(control, control.size / 2.0)
			if control is TabContainer or control is TabBar:
				for i: int in control.get_tab_count():
					if control.get_tab_title(i) == wanted:
						control.current_tab = i
						return ""
			if control is ItemList:
				for i: int in control.item_count:
					var row: String = control.get_item_text(i).replace("\n", " ")
					if row == wanted or not exact and row.begins_with(wanted):
						control.ensure_current_is_visible()
						await _frames(1)
						var rect: Rect2 = control.get_item_rect(i)
						control.get_v_scroll_bar().value = maxf(0.0, rect.position.y - 20.0)
						return await _hit(control, rect.get_center() - Vector2(0, control.get_v_scroll_bar().value))
			if control is LineEdit and control.placeholder_text == wanted:
				return await _hit(control, control.size / 2.0)
	return "nothing to press has that text"

func _hit(control: Control, at: Vector2) -> String:
	var parent := control.get_parent()
	while parent != null:
		if parent is ScrollContainer:
			parent.ensure_control_visible(control)
			await _frames(2)
			break
		parent = parent.get_parent()
	var window := control.get_window()
	if window != get_tree().root and not window.is_embedded():
		return "its window is not embedded"
	_click_in(window, control.get_global_transform_with_canvas() * at)
	return ""

func _click_in(window: Window, at: Vector2) -> void:
	if window == get_tree().root:
		_click_screen_with(at, [])
		return
	for pressed: bool in [true, false]:
		var event := InputEventMouseButton.new()
		event.button_index = MOUSE_BUTTON_LEFT
		event.pressed = pressed
		event.position = at
		event.global_position = at
		window.push_input(event, true)

## The first list after a label called `label`, or a list whose shown choice is `label`.
func _pick_from(label: String, item: String) -> String:
	var after := false
	for control: Control in _controls():
		if control is Label and _text_of(control) == label:
			after = true
		elif control is OptionButton and (after or _text_of(control) == label):
			for i: int in control.item_count:
				if control.get_item_text(i) == item:
					control.select(i)
					control.item_selected.emit(i)
					return ""
			return "that list has no %s" % item
	return "no list there"

func _shown(wanted: String, patience_ms: int) -> bool:
	var give_up := Time.get_ticks_msec() + patience_ms
	while true:
		for control: Control in _controls():
			if wanted in _text_of(control):
				return true
			if control is ItemList:
				for i: int in control.item_count:
					if wanted in control.get_item_text(i):
						return true
		if Time.get_ticks_msec() >= give_up:
			return false
		await get_tree().process_frame
	return false
