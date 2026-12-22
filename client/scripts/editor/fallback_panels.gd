## Plain stand-ins for the panels in `panels/`, used only where a panel script is missing (see `README.md`).

const Kit := preload("res://scripts/editor/ui_kit.gd")
const UiTheme := preload("res://scripts/ui/ui_theme.gd")

class Palette extends VBoxContainer:
	var state: RefCounted
	var _search := LineEdit.new()
	var _list := ItemList.new()
	var _keys: Array = []

	func setup(shared: RefCounted) -> void:
		state = shared
		size_flags_vertical = Control.SIZE_EXPAND_FILL
		_search.placeholder_text = "Search (/)"
		_search.text_changed.connect(func(_text: String) -> void: _fill())
		_search.text_submitted.connect(func(_text: String) -> void:
			if not _keys.is_empty():
				_pick(0)
			_search.release_focus())
		add_child(_search)
		_list.size_flags_vertical = Control.SIZE_EXPAND_FILL
		_list.focus_mode = Control.FOCUS_NONE
		_list.item_selected.connect(_pick)
		add_child(_list)
		_fill()

	func _fill() -> void:
		_list.clear()
		_keys = []
		var wanted := _search.text.to_lower()
		var all: Array = state.doc.catalogue()
		all.sort_custom(func(a: Dictionary, b: Dictionary) -> bool: return a.name < b.name)
		for entry: Dictionary in all:
			if wanted.is_empty() or String(entry.name).to_lower().contains(wanted) or String(entry.key).contains(wanted):
				_list.add_item("%s  (%s)" % [entry.name, entry.category])
				_keys.append(entry)

	func _pick(index: int) -> void:
		state.set_brush({"type": "entry", "kind": _keys[index].kind, "key": _keys[index].key, "rot": 0})

	func focus_search() -> void:
		_search.grab_focus()
		_search.select_all()

class Inspector extends VBoxContainer:
	var state: RefCounted
	var _name := Label.new()
	var _facts := Label.new()

	func setup(shared: RefCounted) -> void:
		state = shared
		add_child(_name)
		_facts.autowrap_mode = TextServer.AUTOWRAP_WORD_SMART
		_facts.add_theme_color_override(&"font_color", UiTheme.DIM)
		add_child(_facts)
		state.selection_changed.connect(func(_uids: PackedInt64Array) -> void: _show())
		_show()

	func _show() -> void:
		if state.selection.size() != 1:
			_name.text = "%d selected" % state.selection.size() if state.selection.size() > 1 else "Nothing selected"
			_facts.text = ""
			return
		var entry: Dictionary = state.doc.entry(state.selection[0])
		_name.text = String(entry.get("key", ""))
		var lines := []
		for field: String in entry:
			if field not in ["uid", "key"]:
				lines.append("%s: %s" % [field, entry[field]])
		_facts.text = "\n".join(lines)

class Problems extends VBoxContainer:
	var state: RefCounted
	var _title := Label.new()
	var _list := ItemList.new()
	var _found: Array = []
	var _wait := 0.0

	func setup(shared: RefCounted) -> void:
		state = shared
		size_flags_vertical = Control.SIZE_EXPAND_FILL
		add_child(_title)
		_list.size_flags_vertical = Control.SIZE_EXPAND_FILL
		_list.focus_mode = Control.FOCUS_NONE
		_list.item_clicked.connect(func(index: int, _at: Vector2, _button: int) -> void:
			var problem: Dictionary = _found[index]
			state.fly_to(problem.tile, problem.square.z, problem.uid))
		add_child(_list)
		state.document_changed.connect(func(_delta: Dictionary) -> void: _wait = 0.25)
		_fill()

	func _process(delta: float) -> void:
		if _wait > 0.0:
			_wait -= delta
			if _wait <= 0.0:
				_fill()

	func _fill() -> void:
		_found = state.doc.problems()
		_title.text = "Problems (%d)" % _found.size()
		_list.clear()
		for problem: Dictionary in _found:
			_list.add_item("%s %s" % ["!" if problem.severity == "error" else "?", problem.message])

class Stage extends HBoxContainer:
	var state: RefCounted
	var _var := OptionButton.new()
	var _value: SpinBox

	func setup(shared: RefCounted) -> void:
		state = shared
		add_child(Kit.label("Stage"))
		_var.focus_mode = Control.FOCUS_NONE
		_var.add_item("All")
		for key: String in state.doc.vars():
			_var.add_item(key.trim_prefix("var."))
			_var.set_item_metadata(_var.item_count - 1, key)
		_var.item_selected.connect(func(_index: int) -> void: _tell())
		add_child(_var)
		_value = Kit.spin(0, 999, 1, 0, func(_v: float) -> void: _tell())
		add_child(_value)

	func _tell() -> void:
		var key: Variant = _var.get_selected_metadata()
		state.set_stage({} if key == null else {"var": key, "value": int(_value.value), "give": true})

## Save, and the question asked before unsaved work is left behind.
class Files extends Node:
	var state: RefCounted
	var shell: CanvasLayer

	func setup(shared: RefCounted) -> void:
		state = shared

	## Write the files and have the server reread them; `then.call(ok)` if `then` is set.
	func save(then: Callable, force := false) -> void:
		var result: Dictionary = state.doc.save(force)
		if not result.ok:
			var errors: Array = result.get("problems", []).filter(func(p: Dictionary) -> bool: return p.severity == "error")
			if not force and not errors.is_empty():
				shell.confirm("The game will not start with this:\n%s\n\nSave anyway?" % errors[0].message, "Save anyway",
					save.bind(then, true))
				return
			state.say("Not saved: %s" % result.get("error", ""), true)
			_done(then, false)
			return
		if state.doc.get("preview") == true:
			state.say("Preview document: nothing was written to disk")
			_done(then, true)
			return
		state.say("Saved %d files. Reloading..." % result.written.size())
		state.reload_server.call(func(ok: bool, message: String) -> void:
			state.say(message, not ok)
			_done(then, ok))

	func _done(then: Callable, ok: bool) -> void:
		if then.is_valid():
			then.call(ok)

	## Call `then` once it is safe to leave the document behind.
	func guard(then: Callable) -> void:
		var unsaved: int = state.doc.dirty().size()
		if unsaved == 0:
			then.call()
		else:
			shell.confirm("%d map squares are unsaved and will be lost." % unsaved, "Discard", then)
