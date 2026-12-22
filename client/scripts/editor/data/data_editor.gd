extends CanvasLayer
## The data editor (developer builds): `F6` in the game or the map editor. Definitions on the left, the chosen one's
## fields in the middle, what it looks like and what names it on the right. `docs/design/data-editor.md`.

const Schema := preload("res://scripts/editor/data/data_schema.gd")
const Form := preload("res://scripts/editor/data/data_form.gd")
const Picker := preload("res://scripts/editor/data/picker.gd")
const ModelView := preload("res://scripts/editor/data/model_view.gd")
const Dialogs := preload("res://scripts/editor/data/data_dialogs.gd")
const Modal := preload("res://scripts/editor/panels/modal.gd")
const CommandPalette := preload("res://scripts/editor/panels/command_palette.gd")
const Kit := preload("res://scripts/editor/panels/panel_kit.gd")
const IconMaker := preload("res://scripts/editor/data/icon_maker.gd")
const ScriptView := preload("res://scripts/editor/data/script_view.gd")
const ItemIcons := preload("res://scripts/ui/item_icons.gd")
const UiTheme := preload("res://scripts/ui/ui_theme.gd")
const RECOVERY_DIR := "user://data_recovery"
const MODELS := "res://models/"
## In the order they are met when making something; what the schema has beside these comes after.
const KINDS := ["item", "npc", "object", "recipe", "shop", "quest", "ability"]
const PROBLEM_DELAY := 0.25

signal closed

var doc: Object
var schema := Schema.new()
var content_dir: String
var kind := "item"
var key := ""
var search := LineEdit.new()
var list := Tree.new()
var form := Form.new()
var script_view: VBoxContainer
var scripting := false  # the script is shown in place of the form
var _no_script := VBoxContainer.new()
var _script_problems: Array = []  # what the server said of scripts when it last read them
var dialogs: Node
var problems: Array = []
var _world: Node
var _names := {}  # key -> {name, model}
var _models: Array = []
var _tabs := {}  # kind -> Button
var _seen := {}  # kind -> the key last shown
var _back: Array = []
var _forward: Array = []
var _heading := Label.new()
var _where := Label.new()
var _actions := HFlowContainer.new()
var _help := Label.new()
var _status := Label.new()
var _undo: Button
var _redo: Button
var _save: Button
var _preview := ModelView.new()
var _icon := TextureRect.new()
var _icon_note := Label.new()
var _picture := Control.new()
var _side := TabContainer.new()
var _uses := Tree.new()
var _problem_list := Tree.new()
var _problem_wait := -1.0
var _listing := false
var _alike := {}  # name -> how many of the kind have it
var _changed := {}
var _then_play := PackedStringArray()
var _playing := false
var _waiting := 0  # reloads asked for and not answered yet
var _models_were := {}  # item -> the model its picture is of

func _init(world: Node, content: String) -> void:
	_world = world
	content_dir = content
	layer = 55
	visible = false

## False, with the reason printed, if the content cannot be opened.
func open_content() -> bool:
	doc = ClassDB.instantiate("DataDocument")
	if doc == null:
		push_error("data editor: the client extension has no DataDocument; build it (`studio build`)")
		return false
	var error: String = doc.open(content_dir)
	if error.is_empty() and not schema.load_from(content_dir):
		error = schema.error
	if not error.is_empty():
		push_error("data editor: %s" % error)
		return false
	_read_names()
	_remember_models()
	_build()
	dialogs = Dialogs.new(self)
	add_child(dialogs)
	doc.set_recovery_dir(Kit.recovery_dir(RECOVERY_DIR))
	return true

# ---- the window ----

func _build() -> void:
	var back := PanelContainer.new()
	back.theme = Kit.theme()
	back.set_anchors_and_offsets_preset(Control.PRESET_FULL_RECT)
	add_child(back)
	var ground := StyleBoxFlat.new()
	ground.bg_color = UiTheme.BEZEL_BOTTOM
	ground.set_content_margin_all(UiTheme.GAP)
	back.add_theme_stylebox_override(&"panel", ground)
	var column := VBoxContainer.new()
	column.add_theme_constant_override(&"separation", UiTheme.GAP)
	back.add_child(column)
	column.add_child(_top_bar())
	var split := HBoxContainer.new()
	split.size_flags_vertical = Control.SIZE_EXPAND_FILL
	split.add_theme_constant_override(&"separation", UiTheme.GAP)
	column.add_child(split)
	split.add_child(_left())
	split.add_child(_middle())
	split.add_child(_right())
	_status.theme_type_variation = &"Note"
	_status.clip_text = true
	column.add_child(_status)

func _top_bar() -> Control:
	var bar := HBoxContainer.new()
	bar.add_theme_constant_override(&"separation", UiTheme.TIGHT)
	var kinds: Array = KINDS.duplicate()
	for more: String in schema.kinds():
		if more not in kinds:
			kinds.append(more)
	for name: String in kinds:
		if name == "var":
			bar.add_child(VSeparator.new())
		var tab := Kit.toggle(_plural(name).capitalize())
		tab.pressed.connect(show_kind.bind(name))
		bar.add_child(tab)
		_tabs[name] = tab
	var gap := Control.new()
	gap.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	bar.add_child(gap)
	_undo = Kit.chip("Undo", undo)
	_redo = Kit.chip("Redo", redo)
	_save = Kit.chip("Save", save, "Ctrl+S")
	for button: Button in [_undo, _redo, _save, Kit.chip("Play", play, "F5   Save, and try it in the game"), Kit.chip("Close", close, "Esc")]:
		bar.add_child(button)
	return bar

func _panel(width: int) -> Array:
	var panel := PanelContainer.new()
	if width > 0:
		panel.custom_minimum_size.x = width
	else:
		panel.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	var column := VBoxContainer.new()
	column.add_theme_constant_override(&"separation", UiTheme.GAP)
	panel.add_child(column)
	return [panel, column]

func _left() -> Control:
	var made := _panel(300)
	var row := HBoxContainer.new()
	row.add_theme_constant_override(&"separation", UiTheme.TIGHT)
	search.placeholder_text = "search"
	search.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	search.text_changed.connect(func(_t: String) -> void: fill_list())
	search.gui_input.connect(_search_key)
	row.add_child(search)
	row.add_child(Kit.chip("New", func() -> void: dialogs.create(), "Ctrl+N"))
	made[1].add_child(row)
	list.columns = 2
	list.hide_root = true
	list.focus_mode = Control.FOCUS_NONE
	list.select_mode = Tree.SELECT_ROW
	list.allow_rmb_select = true
	list.size_flags_vertical = Control.SIZE_EXPAND_FILL
	list.set_column_expand_ratio(0, 5)
	list.set_column_expand_ratio(1, 2)
	list.set_column_clip_content(0, true)
	list.set_column_clip_content(1, true)
	list.item_selected.connect(func() -> void:
		if not _listing and list.get_selected().get_metadata(0) is String:
			show_key(list.get_selected().get_metadata(0)))
	made[1].add_child(list)
	return made[0]

func _middle() -> Control:
	var made := _panel(0)
	var head := HBoxContainer.new()
	head.add_theme_constant_override(&"separation", UiTheme.GAP)
	_heading.theme_type_variation = &"Title"
	head.add_child(_heading)
	_where.theme_type_variation = &"Note"
	_where.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	_where.clip_text = true
	head.add_child(_where)
	made[1].add_child(head)
	_actions.add_theme_constant_override(&"h_separation", UiTheme.TIGHT)
	made[1].add_child(_actions)
	form.host = {"doc": doc, "schema": schema, "names": name_of, "pick": pick, "pick_model": pick_model, "slots": _slots,
		"here": _here, "say": say, "script_field": dialogs_script_field}
	form.size_flags_vertical = Control.SIZE_EXPAND_FILL
	form.help.connect(func(text: String) -> void: _help.text = text)
	form.follow.connect(show_key)
	made[1].add_child(form)
	script_view = ScriptView.new(doc, content_dir)
	made[1].add_child(script_view)
	_no_script.size_flags_vertical = Control.SIZE_EXPAND_FILL
	made[1].add_child(_no_script)
	_help.theme_type_variation = &"Note"
	_help.autowrap_mode = TextServer.AUTOWRAP_WORD_SMART
	_help.max_lines_visible = 2
	_help.custom_minimum_size.y = 34
	made[1].add_child(_help)
	return made[0]

func _right() -> Control:
	var made := _panel(320)
	_picture.custom_minimum_size.y = 230
	made[1].add_child(_picture)
	_picture.add_child(_preview)
	_preview.set_anchors_and_offsets_preset(Control.PRESET_FULL_RECT)
	_icon.position = Vector2(4, 4)
	_icon.size = Vector2(64, 64)
	_icon.mouse_filter = Control.MOUSE_FILTER_IGNORE
	_picture.add_child(_icon)
	_icon_note.theme_type_variation = &"Note"
	_icon_note.mouse_filter = Control.MOUSE_FILTER_IGNORE
	_picture.add_child(_icon_note)
	_side.tab_focus_mode = Control.FOCUS_NONE
	_side.size_flags_vertical = Control.SIZE_EXPAND_FILL
	made[1].add_child(_side)
	for one: Array in [[_uses, "Used by"], [_problem_list, "Problems"]]:
		var tree: Tree = one[0]
		tree.name = one[1]
		tree.hide_root = true
		tree.focus_mode = Control.FOCUS_NONE
		tree.columns = 2 if tree == _uses else 1
		tree.select_mode = Tree.SELECT_ROW
		_side.add_child(tree)
		tree.item_selected.connect(func() -> void:
			var to: Variant = tree.get_selected().get_metadata(0)
			if to is String and doc.has(to):
				show_key.call_deferred(to)
			elif to is String and to.begins_with("scripts/server/"):
				go_to_script.call_deferred(to.get_slice(":", 0), int(to.get_slice(":", 1))))
	_uses.set_column_clip_content(0, true)
	_uses.set_column_clip_content(1, true)
	return made[0]

# ---- opening and closing ----

func enter(at := "") -> void:
	if visible:
		return
	visible = true
	Modal.open_count += 1  # the map editor behind leaves the keys alone
	var fresh: PackedStringArray = doc.refresh()
	if not fresh.is_empty():
		_read_names()
	if key.is_empty() or not at.is_empty():
		show_key(at if doc.has(at) else doc.keys(kind)[0])
	else:
		refresh()
	dialogs.offer_recovery()

func close() -> void:
	if not visible:
		return
	_commit()
	dialogs.guard(func() -> void:
		visible = false
		Modal.open_count -= 1
		closed.emit())

func _notification(what: int) -> void:
	# Another program may have changed the files meanwhile.
	if what == NOTIFICATION_APPLICATION_FOCUS_IN and visible and doc != null and not doc.refresh().is_empty():
		_read_names()
		refresh()
		say("Read again what changed on disk.")

# ---- what is shown ----

func show_kind(name: String) -> void:
	search.text = ""
	var last: String = _seen.get(name, "")
	if doc.has(last):
		show_key(last)
		return
	var keys: PackedStringArray = doc.keys(name)
	kind = name
	if keys.is_empty():
		key = ""
		refresh()
	else:
		show_key(keys[0])

func show_key(which: String, remember := true) -> void:
	_commit()
	if remember and which != key and not key.is_empty():
		_back.append(key)
		_forward.clear()
	key = which
	if key.get_slice(".", 0) != kind:
		search.text = ""
	kind = key.get_slice(".", 0)
	if kind not in ["npc", "object", "item", "quest", "var"]:
		scripting = false
	_seen[kind] = key
	refresh()

func go_back(from: Array, to: Array) -> void:
	while not from.is_empty():
		var last: String = from.pop_back()
		if doc.has(last):
			to.append(key)
			show_key(last, false)
			return

## Everything, after the document changed by more than a field.
func refresh() -> void:
	for name: String in _tabs:
		_tabs[name].set_pressed_no_signal(name == kind)
	fill_list()
	form.show_key(key)
	_show_script()
	_after_change()

# ---- its script ----

func show_script(on: bool) -> void:
	_commit()
	scripting = on
	refresh()

## The scripts that name what is shown, with the line where: a quest's by its var.
func scripts_of(which: String) -> Array:
	var out: Array = []
	if not doc.has(which):
		return out
	for use: Dictionary in _uses_of(which):
		if use.file.begins_with("scripts/server/"):
			out.append({"file": use.file, "line": use.line})
	return out

func _show_script() -> void:
	var files := scripts_of(key) if scripting else []
	form.visible = not scripting
	_help.visible = not scripting
	script_view.visible = scripting and not files.is_empty()
	_no_script.visible = scripting and files.is_empty()
	script_view.offer(files)
	Kit.clear(_no_script)
	if not _no_script.visible:
		return
	_no_script.add_child(Kit.note("No script names it."))
	if kind == "quest" and doc.has(key):
		_no_script.add_child(Kit.chip("Write its script", dialogs.quest_script, "A start that works: it is offered, it wants something, it ends"))

func _uses_of(which: String) -> Array:
	var found: Array = doc.uses(which)
	if which.begins_with("quest."):
		var named: String = doc.value(which).get("var", "")
		found += doc.uses(named if not named.is_empty() else "var." + which.get_slice(".", 1)).filter(func(u: Dictionary) -> bool: return u.key != which)
	return found

func go_to_script(file: String, line: int) -> void:
	if not scripting:
		show_script(true)
	script_view.visible = true
	_no_script.visible = false
	script_view.show_file(file, line)
	script_view.mark(line)

## After any change: what depends on the content but is not being typed in.
func _after_change() -> void:
	_changed.clear()
	for one: String in doc.changed_keys():
		_changed[one] = true
	_mark_rows()
	_show_head()
	_show_picture()
	_show_uses()
	_problem_wait = PROBLEM_DELAY

func _show_head() -> void:
	var there: bool = doc.has(key)
	_heading.text = name_of(key) if there else ""
	_where.text = "%s     %s:%d" % [key, doc.file_of(key), doc.line_of(key)] if there else ""
	_undo.disabled = doc.undo_label().is_empty()
	_undo.tooltip_text = "Ctrl+Z   " + doc.undo_label()
	_redo.disabled = doc.redo_label().is_empty()
	_redo.tooltip_text = "Ctrl+Y   " + doc.redo_label()
	var dirty: PackedStringArray = doc.dirty()
	_save.disabled = dirty.is_empty()
	_save.text = "Save" if dirty.is_empty() else "Save (%d)" % dirty.size()
	_save.tooltip_text = "Ctrl+S   " + ", ".join(dirty)
	Kit.clear(_actions)
	if not there:
		return
	if kind in ["npc", "object", "item", "quest", "var"]:
		for view: Array in [["Fields", false], ["Script", true]]:
			var tab := Kit.toggle(view[0])
			tab.tooltip_text = "Ctrl+E"
			tab.set_pressed_no_signal(scripting == view[1])
			tab.pressed.connect(show_script.bind(view[1]))
			_actions.add_child(tab)
		_actions.add_child(VSeparator.new())
	var actions: Array = [["Duplicate", dialogs.duplicate_shown, "Ctrl+D"], ["Rename", dialogs.rename, "F2. Everywhere it is named, too"],
		["Delete", dialogs.delete, ""]]
	match kind:
		"item":
			actions.append(["Recipe for it", dialogs.recipe_for, "A new recipe that makes it"])
			actions.append(["Sell it in", dialogs.sell_in, "Add it to a shop's stock"])
		"npc":
			if not doc.value(key).has("shop"):
				actions.append(["Give it a shop", dialogs.shop_for, "A new shop, which its Trade option opens"])
			actions.append(["Quest from them", dialogs.quest_from, "A new quest they give, with a script that already works"])
	if kind in ["npc", "object", "item"] and _world != null and _world.has_method("place_from_data"):
		actions.append(["Place on the map", _place, "Save, then the map editor with this in hand"])
	for action: Array in actions:
		_actions.add_child(Kit.chip(action[0], action[1], action[2]))

func _place() -> void:
	var held := key
	save(func() -> void:
		close()
		_world.place_from_data(held))

## Save, and be in the game where what is shown can be tried: beside the person or thing, with the item or what it takes
## to make it in the bag, a quest at its start.
func play() -> void:
	var tries := _tries(key) if doc.has(key) else PackedStringArray()
	save(func() -> void:
		_then_play = tries
		if _waiting == 0:
			_go_and_play()
		else:
			_playing = true)

func _go_and_play() -> void:
	var tries := _then_play
	_then_play = PackedStringArray()
	if _world == null:
		return
	visible = false
	Modal.open_count -= 1
	closed.emit()
	if _world.editing_map():
		_world.editor.leave()
	if not tries.is_empty():
		_world.say_to_server("; ".join(tries))

func _tries(which: String) -> PackedStringArray:
	var out := PackedStringArray()
	var value: Dictionary = doc.value(which)
	var name := which.get_slice(".", 1)
	match which.get_slice(".", 0):
		"item":
			out.append("::item " + name)
		"npc", "object":
			out.append_array(_go_to(which))
		"shop":
			for one: String in doc.keys("npc"):
				if doc.value(one).get("shop", "") == which:
					out.append_array(_go_to(one))
					break
		"recipe":
			var how: Dictionary = value.get("data", {})
			for item: String in how.get("inputs", {}):
				out.append("::item %s %d" % [item.trim_prefix("item."), how.inputs[item]])
			if how.get("level", 1) > 1:
				out.append("::setlevel %s %d" % [how.stat.trim_prefix("stat."), how.level])
			out.append_array(_go_to(how.get("station", "")))
		"quest":
			out.append("::var %s 0" % value.get("var", "var." + name).trim_prefix("var."))
			out.append_array(_go_to(value.get("npc", "")))
	return out

## The way to the nearest of it on the maps, if there is one.
func _go_to(which: String) -> PackedStringArray:
	var from := _here()
	var best: Array = []
	var least := INF
	for place: Array in doc.places(which) if not which.is_empty() else []:
		var far := Vector2(place[0] - from[0], place[1] - from[1]).length() + (0.0 if place[2] == from[2] else 1000.0)
		if far < least:
			least = far
			best = place
	return PackedStringArray() if best.is_empty() else PackedStringArray(["::goto %d %d %d" % best])

# ---- the list ----

func fill_list() -> void:
	_listing = true
	list.clear()
	var root := list.create_item()
	var query := search.text.strip_edges()
	var keys: PackedStringArray = doc.keys(kind)
	_alike.clear()
	for one: String in keys:
		_alike[name_of(one)] = _alike.get(name_of(one), 0) + 1
	list.set_column_expand_ratio(0, 3 if _alike.values().any(func(n: int) -> bool: return n > 1) else 6)
	if query.is_empty():
		var files := {}
		for one: String in keys:
			var file: String = doc.file_of(one)
			if not files.has(file):
				var head := list.create_item(root)
				head.set_text(0, file.trim_prefix("data/").trim_suffix(".toml"))
				head.set_selectable(0, false)
				head.set_selectable(1, false)
				head.set_custom_color(0, UiTheme.DIM)
				files[file] = head
			_row(files[file], one)
		for file: String in files:
			files[file].set_text(1, str(files[file].get_child_count()))
			files[file].set_custom_color(1, UiTheme.DIM)
			files[file].set_text_alignment(1, HORIZONTAL_ALIGNMENT_RIGHT)
			files[file].collapsed = files.size() > 1 and file != doc.file_of(key)
	else:
		var ranked: Array = []
		for one: String in keys:
			var score := CommandPalette.score(query, name_of(one), one)
			if score >= 0:
				ranked.append([score, ranked.size(), one])
		ranked.sort()
		for one: Array in ranked:
			_row(root, one[2])
		if ranked.is_empty():
			var none := list.create_item(root)
			none.set_text(0, "Nothing is called that.")
			none.set_selectable(0, false)
	_mark_rows()
	_listing = false

func _row(under: TreeItem, which: String) -> void:
	var row := list.create_item(under)
	row.set_metadata(0, which)
	row.set_text(0, name_of(which))
	if _alike.get(name_of(which), 0) > 1:
		row.set_text(1, which.get_slice(".", 1))  # two of one name are told apart by their keys
	row.set_tooltip_text(0, which)
	row.set_custom_color(1, UiTheme.DIM.darkened(0.2))

func _rows() -> Array:
	var out: Array = []
	var row := list.get_root().get_first_child() if list.get_root() != null else null
	while row != null:
		if row.get_metadata(0) is String:
			out.append(row)
		row = row.get_next_in_tree()
	return out

func _mark_rows() -> void:
	var wrong := {}
	for problem: Dictionary in problems:
		wrong[problem.key] = problem.severity
	_listing = true
	for row: TreeItem in _rows():
		var which: String = row.get_metadata(0)
		row.set_text(0, ("• " if _changed.has(which) else "") + name_of(which))
		if wrong.get(which, "") == "error":
			row.set_custom_color(0, UiTheme.WORSE)
		else:
			row.clear_custom_color(0)
		if which == key and not row.is_selected(0):
			row.select(0)
			list.scroll_to_item(row)
	_listing = false

func _search_key(event: InputEvent) -> void:
	var pressed := event as InputEventKey
	if pressed == null or not pressed.pressed:
		return
	var step: int = {KEY_DOWN: 1, KEY_UP: -1, KEY_ENTER: 0, KEY_KP_ENTER: 0}.get(pressed.keycode, 99)
	if step == 99:
		return
	search.accept_event()
	var rows := _rows()
	if rows.is_empty():
		return
	var at := 0
	for i: int in rows.size():
		if rows[i].get_metadata(0) == key:
			at = clampi(i + step, 0, rows.size() - 1)
	show_key(rows[at].get_metadata(0))
	search.grab_focus()

# ---- names, pictures, uses ----

func _read_names() -> void:
	_names.clear()
	for name: String in schema.kinds():
		for one: String in doc.keys(name):
			_read_name(one)

func _read_name(which: String) -> void:
	var value: Dictionary = doc.value(which)
	var name: String = value.get("name", "")
	if name.is_empty():
		name = which.get_slice(".", 1).replace("_", " ").capitalize()
	_names[which] = {"name": name, "model": value.get("model", "")}

func name_of(which: String) -> String:
	if not _names.has(which) and doc.has(which):
		_read_name(which)
	return _names.get(which, {}).get("name", which)

func model_of(which: String) -> String:
	if not doc.has(which):
		return ""
	var value: Dictionary = doc.value(which)
	match which.get_slice(".", 0):
		"recipe":
			return model_of(value.get("data", {}).get("output", ""))
		"quest":
			return model_of(value.get("npc", ""))
		"shop":
			for one: String in doc.keys("npc"):
				if doc.value(one).get("shop", "") == which:
					return model_of(one)
	return value.get("model", "")

func _show_picture() -> void:
	var item := key
	if kind == "recipe" and doc.has(key):
		item = doc.value(key).get("data", {}).get("output", "")
	var icon: Texture2D = ItemIcons.of(item) if item.begins_with("item.") else null
	_icon.texture = icon
	var model := model_of(key)
	var value: Dictionary = doc.value(key)
	_preview.show_model(model, kind == "object" and doc.has(value.get("mirror_of", "")) and model_of(value.mirror_of) == model)
	_icon_note.text = "No model" if model.is_empty() else ("" if ResourceLoader.exists(MODELS + model) else "%s is not there" % model)

func _show_uses() -> void:
	_uses.clear()
	var root := _uses.create_item()
	var found: Array = _uses_of(key) if doc.has(key) else []
	for use: Dictionary in found:
		var row := _uses.create_item(root)
		if use.key.is_empty():
			row.set_text(0, use.file.trim_prefix("maps/").trim_prefix("scripts/"))
			row.set_text(1, "%d places" % use.count if use.count > 1 else "line %d" % use.line)
			row.set_custom_color(0, UiTheme.DIM)
			if use.file.begins_with("scripts/server/"):
				row.set_metadata(0, "%s:%d" % [use.file, use.line])
		else:
			row.set_metadata(0, use.key)
			row.set_text(0, name_of(use.key))
			row.set_text(1, use.key)
		row.set_tooltip_text(0, "%s:%d" % [use.file, use.line])
		row.set_custom_color(1, UiTheme.DIM)
	if found.is_empty():
		var row := _uses.create_item(root)
		row.set_text(0, "Nothing names it.")
		row.set_custom_color(0, UiTheme.DIM)
	_side.set_tab_title(0, "Used by (%d)" % found.size() if not found.is_empty() else "Used by")

func refresh_problems() -> void:
	_problem_wait = -1.0
	problems = _script_problems + doc.problems()
	for one: String in _changed:
		var model: String = doc.value(one).get("model", "")
		if not model.is_empty() and not FileAccess.file_exists(MODELS + model) and not ResourceLoader.exists(MODELS + model):
			problems.append({"severity": "error", "file": doc.file_of(one), "line": doc.line_of(one), "key": one,
				"message": "there is no model %s" % model})
	_problem_list.clear()
	var root := _problem_list.create_item()
	for problem: Dictionary in problems:
		var row := _problem_list.create_item(root)
		row.set_autowrap_mode(0, TextServer.AUTOWRAP_WORD_SMART)
		var of: String = problem.key if not problem.key.is_empty() else "%s:%d" % [problem.file.get_file(), problem.line]
		row.set_text(0, "%s: %s" % [of, problem.message])
		row.set_tooltip_text(0, "%s:%d" % [problem.file, problem.line])
		row.set_custom_color(0, UiTheme.WORSE if problem.severity == "error" else UiTheme.DIM)
		row.set_metadata(0, problem.key if not problem.key.is_empty() else "%s:%d" % [problem.file, problem.line])
	if problems.is_empty():
		var row := _problem_list.create_item(root)
		row.set_text(0, "None.")
		row.set_custom_color(0, UiTheme.DIM)
	_side.set_tab_title(1, "Problems (%d)" % problems.size() if not problems.is_empty() else "Problems")
	_mark_rows()

## The files are written: pictures for new items, then the map editor and the running game take it all up.
func saved(changed: PackedStringArray, _report: Dictionary) -> void:
	_draw_icons(changed)
	if _world == null:
		return
	if _world.editor != null:
		_world.editor.definitions_changed()
	var said := _status.text
	_waiting += 1
	_world.reload_data(changed, func(ok: bool, message: String) -> void:
		_waiting -= 1
		_script_problems.clear()
		if ok:
			say("%s The game has it." % said)
			if _playing:
				_playing = false
				_go_and_play()
		else:
			_playing = false
			_refused(said, message))

## Written, but the running game stays as it was: say why, and show the line if it is a script's.
func _refused(said: String, message: String) -> void:
	say("%s The game stays as it was: %s" % [said, message.trim_prefix("Data not reloaded: ")], true)
	var at := message.find("scripts/server/")
	if at < 0:
		return
	var file := message.substr(at).get_slice(":", 0)
	var line := int(message.substr(at).get_slice(":", 1))
	var what := message.substr(at + file.length()).trim_prefix(":%d: " % line)
	_script_problems = [{"severity": "error", "file": file, "line": line, "key": "", "message": what}]
	refresh_problems()
	go_to_script(file, line)

## Items whose picture is missing or was of another model. Only the project's own content has its icons beside it.
func _draw_icons(changed: PackedStringArray) -> void:
	if content_dir.simplify_path() != ProjectSettings.globalize_path("res://").path_join("../content").simplify_path():
		return
	for one: String in changed:
		if not one.begins_with("item.") or not doc.has(one):
			continue
		var model: String = doc.value(one).get("model", "")
		if not model.is_empty() and (_models_were.get(one, "") != model or ItemIcons.of(one) == null):
			await IconMaker.draw(self, one, model)
			if one == key:
				_show_picture()
	_remember_models()

func _remember_models() -> void:
	for one: String in doc.keys("item"):
		_models_were[one] = doc.value(one).get("model", "")

# ---- what the form asks for ----

func entries(of: String) -> Array:
	var out: Array = []
	for one: String in doc.keys(of):
		out.append({"key": one, "name": name_of(one), "note": one.get_slice(".", 1), "model": _names.get(one, {}).get("model", "")})
	out.sort_custom(func(a: Dictionary, b: Dictionary) -> bool: return a.name.naturalnocasecmp_to(b.name) < 0)
	return out

func pick(of: String, chosen: String, then: Callable) -> CanvasLayer:
	return Picker.open(self, "Choose %s %s" % ["an" if of[0] in "aeiou" else "a", of], entries(of), chosen, then)

func pick_model(chosen: String, then: Callable) -> CanvasLayer:
	if _models.is_empty():
		_find_models("")
	# Those of its own folder first: the next model for a tool is most likely another tool.
	var folder := chosen.get_base_dir()
	var near := _models.filter(func(m: Dictionary) -> bool: return m.key.get_base_dir() == folder)
	return Picker.open(self, "Choose a model", near + _models.filter(func(m: Dictionary) -> bool: return m.key.get_base_dir() != folder), chosen, then)

func _find_models(folder: String) -> void:
	for file: String in ResourceLoader.list_directory(MODELS + folder):
		if file.ends_with("/"):
			_find_models(folder + file)
		elif file.get_extension() in ["tscn", "glb", "gltf"]:
			_models.append({"key": folder + file, "name": file.get_basename().replace("_", " "), "note": folder.trim_suffix("/"), "model": folder + file})

func _slots(container: String) -> Array:
	return doc.value(container).get("slots", [])

func dialogs_script_field(then: Callable) -> void:
	dialogs.script_field(then)

func _here() -> Array:
	return _world.standing() if _world != null and _world.has_method("standing") else [0, 0, 0]

func say(text: String, bad := false) -> void:
	_status.text = text
	_status.add_theme_color_override(&"font_color", UiTheme.WORSE if bad else UiTheme.TEXT)

# ---- what `document_dialogs.gd` asks ----

func changed() -> PackedStringArray:
	return doc.changed_keys()

func can_show(problem: Dictionary) -> bool:
	return doc.has(problem.key)

func show_problem(problem: Dictionary) -> void:
	show_key(problem.key)

func taken_from_disk() -> void:
	_read_names()
	if doc.has(key):
		refresh()
	else:
		show_kind(kind)

# ---- undo and saving ----

## Take what is typed but not entered.
func _commit() -> void:
	var held := get_viewport().gui_get_focus_owner() if is_inside_tree() else null
	if held != null and is_ancestor_of(held) and held != search:
		held.release_focus()

func undo() -> void:
	_commit()
	_step(doc.undo(), "Undid")

func redo() -> void:
	_commit()
	_step(doc.redo(), "Did again")

func _step(done: Dictionary, what: String) -> void:
	if not done.error.is_empty():
		say(done.error, true)
		return
	if done.label.is_empty():
		return
	_read_names()
	if not doc.has(key):
		var keys: PackedStringArray = doc.keys(kind)
		key = keys[0] if not keys.is_empty() else ""
	refresh()
	say("%s: %s" % [what, done.label])

## Write everything, then have the running game take it up; `then` runs only if it was written.
func save(then := Callable()) -> void:
	_commit()
	dialogs.save(then)

func _process(delta: float) -> void:
	if not visible:
		return
	if _problem_wait > 0.0:
		_problem_wait -= delta
		if _problem_wait <= 0.0:
			refresh_problems()
	var now: String = doc.undo_label() + str(doc.dirty().size())
	if now != _last_state:
		_last_state = now
		_read_name(key) if doc.has(key) else null
		_after_change()

var _last_state := ""

# ---- keys ----

func _input(event: InputEvent) -> void:
	if not visible or Modal.open_count > 1:
		return
	var pressed := event as InputEventKey
	if pressed == null or not pressed.pressed:
		return
	if script_view.code.has_focus() and pressed.keycode in [KEY_Z, KEY_Y, KEY_D] and pressed.ctrl_pressed:
		return  # the text's own undo, and its own Ctrl+D
	if script_view.code.has_focus() and pressed.keycode == KEY_ESCAPE and not script_view.code.get_code_completion_options().is_empty():
		return  # closes what is offered
	var done := true
	match [pressed.keycode, pressed.ctrl_pressed, pressed.alt_pressed]:
		[KEY_S, true, false]:
			save()
		[KEY_F5, false, false]:
			play()
		[KEY_Z, true, false]:
			redo() if pressed.shift_pressed else undo()
		[KEY_Y, true, false]:
			redo()
		[KEY_N, true, false]:
			dialogs.create()
		[KEY_D, true, false]:
			dialogs.duplicate_shown()
		[KEY_E, true, false]:
			show_script(not scripting)
		[KEY_F, true, false]:
			search.grab_focus()
			search.select_all()
		[KEY_P, true, false]:
			CommandPalette.open(self, [_find])
		[KEY_F2, false, false]:
			dialogs.rename()
		[KEY_LEFT, false, true]:
			go_back(_back, _forward)
		[KEY_RIGHT, false, true]:
			go_back(_forward, _back)
		[KEY_ESCAPE, false, false], [KEY_F6, false, false]:
			close()
		_:
			done = false
	if done:
		get_viewport().set_input_as_handled()

func _unhandled_input(event: InputEvent) -> void:
	if visible and event is InputEventKey:
		get_viewport().set_input_as_handled()

func _find(query: String) -> Array:
	var out: Array = []
	if query.is_empty():
		return out
	for which: String in _names:
		var score := CommandPalette.score(query, _names[which].name, which)
		if score >= 0:
			out.append({"text": _names[which].name, "note": which, "score": score, "run": show_key.bind(which)})
	return out

static func _plural(name: String) -> String:
	return {"npc": "people", "ability": "abilities"}.get(name, name + "s")
